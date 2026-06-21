# Constellation pslice Encoder

Constellation-parameterised encoder for pshred/pslice.

The implementation models one proposer batch as one Reed-Solomon block. With
the MCP-recommended geometry, it encodes at most 40,960 source bytes into 40
data shards and 160 coding shards, each with a 1,024-byte payload. Any 40 of
the 200 shards can reconstruct the original batch.

This project intentionally operates below the wire-protocol boundary. MCP wire
headers, Merkle witnesses, signatures, and attestation aggregation are outside
the encoder.

## Layout

```text
core/       # parameterised encoder, decoder, shard types, and RS cache
bench/      # Criterion encode and recovery benchmark matrix
sim/        # UDP attester-loss simulation
docs/       # parameter comparison and verification commands
scripts/    # Linux tc-netem loss experiment
```

## Parameters

| Parameter | Agave baseline | Constellation MCP recommended |
| --- | ---: | ---: |
| Data shards | 32 | 40 |
| Coding shards | 32 | 160 |
| Total shards | 64 | 200 |
| RS payload bytes per shard | 998 | 1,024 |
| Reconstruction minimum | 32 | 40 |
| Maximum raw payload bytes | 31,936 | 40,960 |

The encoder uses the same `reed-solomon-erasure` Galois-8 implementation as
Agave. Correctness is established by encode → loss → decode round trips, with
the recovered bytes compared bit-for-bit to the source batch.

## Commands

The project uses Cargo and provides `just` recipes for the common workflows.

```bash
just test       # all workspace tests
just roundtrip  # Reed-Solomon encode → loss → decode matrix
just sim-local  # loopback UDP simulation with 25% deterministic packet loss
just bench      # Criterion encode and recovery benchmarks
just verify     # formatting, Clippy, and tests
```

Run a custom local-loss percentage with:

```bash
just sim-loss 75
```

The network-namespace experiment requires Linux, `iproute2`, `tc`, and root:

```bash
just netem
```

macOS supports the test suite, local simulation, and benchmarks, but not the
`tc netem` experiment.

## References

[Constellation](https://www.anza.xyz/constellationwhitepaper)