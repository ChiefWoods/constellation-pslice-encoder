use core::{ConstellationParams, PsliceDecoder, PsliceEncoder};
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};

/// Creates deterministic payload bytes of the requested length for benchmark inputs.
fn make_batch(len: usize) -> Vec<u8> {
    (0..len).map(|i| ((i * 73 + 19) % 251) as u8).collect()
}

/// Benchmarks encoding payloads of several sizes with the supported FEC parameter sets.
fn bench_encode_pslice(c: &mut Criterion) {
    let mut group = c.benchmark_group("bench_encode_pslice");
    for (name, params) in [
        ("mcp", ConstellationParams::MCP_RECOMMENDED),
        ("agave", ConstellationParams::AGAVE_FEC_BLOCK),
    ] {
        let encoder = PsliceEncoder::new(params);
        for fraction in [0.25, 0.5, 0.75, 1.0] {
            let batch = make_batch((params.max_payload_bytes() as f64 * fraction) as usize);
            group.bench_with_input(
                BenchmarkId::new(name, format!("{fraction:.2}")),
                &batch,
                |b, batch| {
                    b.iter(|| black_box(encoder.encode(black_box(batch)).unwrap()));
                },
            );
        }
    }
    group.finish();
}

/// Benchmarks reconstruction after retaining varying data and parity shred subsets.
fn bench_recover_pslice(c: &mut Criterion) {
    let mut group = c.benchmark_group("bench_recover_pslice");
    let params = ConstellationParams::MCP_RECOMMENDED;
    let encoder = PsliceEncoder::new(params);
    let decoder = PsliceDecoder::new(params);
    let encoded = encoder
        .encode(&make_batch(params.max_payload_bytes()))
        .unwrap();
    for data_dropped in [0, 4, 8, 16, 32] {
        for parity_kept in [40, 80, 120, 160] {
            let kept: Vec<core::Pshred> = encoded
                .shreds
                .iter()
                .filter(|shred| {
                    if shred.is_data {
                        shred.index as usize >= data_dropped
                    } else {
                        shred.index as usize - params.data_shards < parity_kept
                    }
                })
                .cloned()
                .collect::<Vec<_>>();
            group.bench_with_input(
                BenchmarkId::new("mcp", format!("d{data_dropped}_c{parity_kept}")),
                &kept,
                |b, kept| {
                    b.iter(|| {
                        black_box(
                            decoder
                                .reconstruct(black_box(kept), encoded.original_len)
                                .unwrap(),
                        )
                    });
                },
            );
        }
    }
    let params = ConstellationParams::AGAVE_FEC_BLOCK;
    let encoder = PsliceEncoder::new(params);
    let decoder = PsliceDecoder::new(params);
    let encoded = encoder
        .encode(&make_batch(params.max_payload_bytes()))
        .unwrap();
    for parity_kept in [1, 8, 16, 32] {
        let kept = encoded
            .shreds
            .iter()
            .filter(|shred| {
                !shred.is_data || shred.index as usize - params.data_shards < parity_kept
            })
            .cloned()
            .collect::<Vec<_>>();
        group.bench_with_input(
            BenchmarkId::new("agave", format!("c{parity_kept}")),
            &kept,
            |b, kept| {
                b.iter(|| {
                    black_box(
                        decoder
                            .reconstruct(black_box(kept), encoded.original_len)
                            .unwrap(),
                    )
                });
            },
        );
    }
    group.finish();
}

criterion_group!(benches, bench_encode_pslice, bench_recover_pslice);
criterion_main!(benches);
