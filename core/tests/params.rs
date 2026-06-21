use core::ConstellationParams;

#[test]
fn mcp_recommended_geometry_matches_the_protocol() {
    let params = ConstellationParams::MCP_RECOMMENDED;

    assert_eq!(params.data_shards, 40);
    assert_eq!(params.coding_shards, 160);
    assert_eq!(params.shard_size, 1024);
    assert_eq!(params.num_shards(), 200);
    assert_eq!(params.max_payload_bytes(), 40_960);
    assert_eq!(params.reconstruction_min_shards(), 40);
}
