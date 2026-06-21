#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstellationParams {
    pub data_shards: usize,
    pub coding_shards: usize,
    pub shard_size: usize,
}

impl ConstellationParams {
    pub const AGAVE_FEC_BLOCK: Self = Self {
        data_shards: 32,
        coding_shards: 32,
        shard_size: 998,
    };

    pub const MCP_RECOMMENDED: Self = Self {
        data_shards: 40,
        coding_shards: 160,
        shard_size: 1024,
    };

    pub const fn num_shards(self) -> usize {
        self.data_shards + self.coding_shards
    }

    pub const fn max_payload_bytes(self) -> usize {
        self.data_shards * self.shard_size
    }

    pub const fn reconstruction_min_shards(self) -> usize {
        self.data_shards
    }
}
