use std::fmt;

use reed_solomon_erasure::Error as ReedSolomonError;

use crate::{ConstellationParams, Pshred, ReedSolomonCache};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pslice {
    pub shreds: Vec<Pshred>,
    pub original_len: usize,
}

#[derive(Debug)]
pub enum PsliceError {
    PayloadTooLarge {
        actual: usize,
        maximum: usize,
    },
    InvalidShardIndex(u32),
    DuplicateShardIndex(u32),
    InvalidShardSize {
        index: u32,
        actual: usize,
        expected: usize,
    },
    NotEnoughShards {
        present: usize,
        required: usize,
    },
    OriginalLengthTooLarge {
        actual: usize,
        maximum: usize,
    },
    ReedSolomon(ReedSolomonError),
}

impl fmt::Display for PsliceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PayloadTooLarge { actual, maximum } => {
                write!(f, "payload of {actual} bytes exceeds {maximum} bytes")
            }
            Self::InvalidShardIndex(index) => write!(f, "invalid shard index {index}"),
            Self::DuplicateShardIndex(index) => write!(f, "duplicate shard index {index}"),
            Self::InvalidShardSize {
                index,
                actual,
                expected,
            } => write!(f, "shard {index} has size {actual}, expected {expected}"),
            Self::NotEnoughShards { present, required } => {
                write!(f, "only {present} shards present; {required} required")
            }
            Self::OriginalLengthTooLarge { actual, maximum } => {
                write!(f, "original length {actual} exceeds {maximum} bytes")
            }
            Self::ReedSolomon(error) => write!(f, "Reed-Solomon error: {error:?}"),
        }
    }
}

impl std::error::Error for PsliceError {}

impl From<ReedSolomonError> for PsliceError {
    fn from(error: ReedSolomonError) -> Self {
        Self::ReedSolomon(error)
    }
}

pub struct PsliceEncoder {
    params: ConstellationParams,
    cache: ReedSolomonCache,
}

impl PsliceEncoder {
    pub fn new(params: ConstellationParams) -> Self {
        Self {
            params,
            cache: ReedSolomonCache::default(),
        }
    }

    pub fn encode(&self, batch: &[u8]) -> Result<Pslice, PsliceError> {
        if batch.len() > self.params.max_payload_bytes() {
            return Err(PsliceError::PayloadTooLarge {
                actual: batch.len(),
                maximum: self.params.max_payload_bytes(),
            });
        }

        let mut padded = vec![0; self.params.max_payload_bytes()];
        padded[..batch.len()].copy_from_slice(batch);
        let mut shreds = (0..self.params.num_shards())
            .map(|index| Pshred {
                index: index as u32,
                is_data: index < self.params.data_shards,
                payload: if index < self.params.data_shards {
                    padded[index * self.params.shard_size..(index + 1) * self.params.shard_size]
                        .to_vec()
                } else {
                    vec![0; self.params.shard_size]
                },
            })
            .collect::<Vec<_>>();
        let mut payloads = shreds
            .iter_mut()
            .map(|shred| shred.payload.as_mut_slice())
            .collect::<Vec<_>>();
        self.cache
            .get(self.params.data_shards, self.params.coding_shards)?
            .encode(&mut payloads)?;

        Ok(Pslice {
            shreds,
            original_len: batch.len(),
        })
    }
}

pub struct PsliceDecoder {
    params: ConstellationParams,
    cache: ReedSolomonCache,
}

impl PsliceDecoder {
    pub fn new(params: ConstellationParams) -> Self {
        Self {
            params,
            cache: ReedSolomonCache::default(),
        }
    }

    pub fn reconstruct(
        &self,
        shreds: &[Pshred],
        original_len: usize,
    ) -> Result<Vec<u8>, PsliceError> {
        if original_len > self.params.max_payload_bytes() {
            return Err(PsliceError::OriginalLengthTooLarge {
                actual: original_len,
                maximum: self.params.max_payload_bytes(),
            });
        }

        let mut slots = vec![None; self.params.num_shards()];
        for shred in shreds {
            let index = usize::try_from(shred.index)
                .map_err(|_| PsliceError::InvalidShardIndex(shred.index))?;
            if index >= slots.len() {
                return Err(PsliceError::InvalidShardIndex(shred.index));
            }
            if shred.payload.len() != self.params.shard_size {
                return Err(PsliceError::InvalidShardSize {
                    index: shred.index,
                    actual: shred.payload.len(),
                    expected: self.params.shard_size,
                });
            }
            if slots[index].replace(shred.payload.clone()).is_some() {
                return Err(PsliceError::DuplicateShardIndex(shred.index));
            }
        }

        let present = slots.iter().filter(|shard| shard.is_some()).count();
        if present < self.params.reconstruction_min_shards() {
            return Err(PsliceError::NotEnoughShards {
                present,
                required: self.params.reconstruction_min_shards(),
            });
        }
        self.cache
            .get(self.params.data_shards, self.params.coding_shards)?
            .reconstruct(&mut slots)?;

        Ok(slots[..self.params.data_shards]
            .iter()
            .flat_map(|shard| shard.as_ref().expect("data shards reconstructed"))
            .copied()
            .take(original_len)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::PsliceDecoder;

    #[test]
    fn decoder_is_part_of_the_pslice_module() {
        let _ = std::mem::size_of::<PsliceDecoder>();
    }
}
