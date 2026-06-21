#!/usr/bin/env bash
set -euo pipefail

if ! command -v tc >/dev/null || ! command -v ip >/dev/null; then
  echo "SKIP: tc netem requires Linux iproute2. Run the local simulator instead."
  exit 0
fi

if [[ ${EUID} -eq 0 ]]; then
  tc_cmd=(tc)
else
  sudo -v
  tc_cmd=(sudo tc)
fi

mkdir -p artifacts/netem
csv=artifacts/netem/results.csv
echo "loss_percent,shards_received,reconstruction_ok" > "$csv"
remove_netem() {
  "${tc_cmd[@]}" qdisc del dev lo root 2>/dev/null || true
}
trap remove_netem EXIT
for loss in 0 10 25 50 80 90; do
  "${tc_cmd[@]}" qdisc replace dev lo root netem loss "$loss%"
  result=$(cargo run -q -p sim -- --loss-percent "$loss")
  remove_netem
  received=$(echo "$result" | sed -n 's/.*"shards_received":\([0-9]*\).*/\1/p')
  ok=$(echo "$result" | sed -n 's/.*"reconstruction_ok":\(true\|false\).*/\1/p')
  if [[ "$received" -lt 40 && "$ok" == true ]]; then
    echo "decoder reported reconstruction with fewer than 40 shards" >&2
    exit 1
  fi
  echo "$loss,$received,$ok" >> "$csv"
  echo "$result"
done
