use std::{io, net::UdpSocket, time::Duration};

use core::{ConstellationParams, Pshred, PsliceDecoder, PsliceEncoder};

fn value(args: &[String], flag: &str, default: usize) -> usize {
    args.iter()
        .position(|arg| arg == flag)
        .and_then(|i| args.get(i + 1))
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn string_value(args: &[String], flag: &str, default: &str) -> String {
    args.iter()
        .position(|arg| arg == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| default.to_owned())
}

fn receive(socket: &UdpSocket, shard_size: usize, expected: usize) -> io::Result<Vec<Pshred>> {
    let mut received = Vec::new();
    let mut buffer = vec![0; shard_size + 4];
    while received.len() < expected {
        match socket.recv_from(&mut buffer) {
            Ok((len, _)) if len == buffer.len() => {
                let index = u32::from_le_bytes(buffer[..4].try_into().expect("four bytes"));
                received.push(Pshred {
                    index,
                    is_data: index < 40,
                    payload: buffer[4..].to_vec(),
                });
            }
            Ok(_) => continue,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                break
            }
            Err(error) => return Err(error),
        }
    }
    Ok(received)
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let local = args.iter().any(|arg| arg == "--local");
    let loss_percent = value(&args, "--loss-percent", 0).min(100);
    let batch_size = value(&args, "--batch-size", 8192)
        .min(ConstellationParams::MCP_RECOMMENDED.max_payload_bytes());
    let bind = string_value(&args, "--bind", "127.0.0.1:9900");
    let params = ConstellationParams::MCP_RECOMMENDED;
    let batch = (0..batch_size)
        .map(|i| ((i * 31 + 17) % 251) as u8)
        .collect::<Vec<_>>();
    let encoder = PsliceEncoder::new(params);
    let decoder = PsliceDecoder::new(params);
    let encoded = encoder.encode(&batch).expect("valid batch");
    let receiver = UdpSocket::bind(&bind).expect("bind receiver");
    receiver
        .set_read_timeout(Some(Duration::from_millis(250)))
        .expect("set timeout");
    let sender = UdpSocket::bind("127.0.0.1:0").expect("bind sender");
    for shred in &encoded.shreds {
        if local && (shred.index as usize * 37 + 11) % 100 < loss_percent {
            continue;
        }
        let mut packet = Vec::with_capacity(params.shard_size + 4);
        packet.extend_from_slice(&shred.index.to_le_bytes());
        packet.extend_from_slice(&shred.payload);
        sender.send_to(&packet, &bind).expect("send shred");
    }
    let received =
        receive(&receiver, params.shard_size, encoded.shreds.len()).expect("receive shreds");
    let reconstruction_ok = decoder
        .reconstruct(&received, encoded.original_len)
        .map(|recovered| recovered == batch)
        .unwrap_or(false);
    println!("{{\"loss_percent\":{loss_percent},\"shards_sent\":{},\"shards_received\":{},\"reconstruction_ok\":{reconstruction_ok},\"reconstruction_threshold\":{}}}", encoded.shreds.len(), received.len(), params.reconstruction_min_shards());
    if !reconstruction_ok && received.len() >= params.reconstruction_min_shards() {
        std::process::exit(1);
    }
}
