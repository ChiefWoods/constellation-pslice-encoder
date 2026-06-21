use core::{ConstellationParams, PsliceDecoder, PsliceEncoder};

fn bytes(len: usize) -> Vec<u8> {
    (0..len).map(|i| ((i * 31 + 17) % 251) as u8).collect()
}

fn roundtrip(params: ConstellationParams, batch: &[u8], drop_indices: &[u32]) {
    let encoder = PsliceEncoder::new(params);
    let decoder = PsliceDecoder::new(params);
    let encoded = encoder.encode(batch).unwrap();
    let kept = encoded
        .shreds
        .iter()
        .filter(|shred| !drop_indices.contains(&shred.index))
        .cloned()
        .collect::<Vec<_>>();

    assert_eq!(
        decoder.reconstruct(&kept, encoded.original_len).unwrap(),
        batch
    );
}

#[test]
fn mcp_roundtrips_full_payload_without_loss() {
    let params = ConstellationParams::MCP_RECOMMENDED;
    roundtrip(params, &bytes(params.max_payload_bytes()), &[]);
}

#[test]
fn mcp_roundtrips_at_reconstruction_threshold() {
    let params = ConstellationParams::MCP_RECOMMENDED;
    let dropped = (40..160).collect::<Vec<_>>();
    roundtrip(params, &bytes(8192), &dropped);
}

#[test]
fn mcp_roundtrips_from_a_deterministic_random_subset() {
    let params = ConstellationParams::MCP_RECOMMENDED;
    let dropped = (0..200).filter(|index| index % 5 != 0).collect::<Vec<_>>();
    roundtrip(params, &bytes(12_345), &dropped);
}

#[test]
fn mcp_rejects_fewer_than_reconstruction_threshold_shards() {
    let params = ConstellationParams::MCP_RECOMMENDED;
    let encoder = PsliceEncoder::new(params);
    let decoder = PsliceDecoder::new(params);
    let encoded = encoder.encode(&bytes(512)).unwrap();
    let kept = encoded.shreds[..39].to_vec();

    assert!(decoder.reconstruct(&kept, encoded.original_len).is_err());
}

#[test]
fn agave_geometry_roundtrips() {
    let params = ConstellationParams::AGAVE_FEC_BLOCK;
    let dropped = (0..64).filter(|index| index % 2 == 0).collect::<Vec<_>>();
    roundtrip(params, &bytes(10_001), &dropped);
}

#[test]
fn mcp_roundtrips_empty_and_partial_batches() {
    let params = ConstellationParams::MCP_RECOMMENDED;
    roundtrip(params, &[], &[]);
    roundtrip(params, &bytes(1023), &[0, 2, 4, 6, 8, 10, 12, 14]);
}

#[test]
fn reconstructed_batch_reencodes_to_the_original_shards() {
    let params = ConstellationParams::MCP_RECOMMENDED;
    let encoder = PsliceEncoder::new(params);
    let decoder = PsliceDecoder::new(params);
    let encoded = encoder.encode(&bytes(7777)).unwrap();
    let kept = encoded.shreds[0..40].to_vec();
    let recovered = decoder.reconstruct(&kept, encoded.original_len).unwrap();
    let reencoded = encoder.encode(&recovered).unwrap();

    assert_eq!(reencoded.shreds, encoded.shreds);
}
