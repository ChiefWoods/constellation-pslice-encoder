use std::sync::{Arc, OnceLock, RwLock};

use lru::LruCache;
use reed_solomon_erasure::{galois_8::ReedSolomon, Error};

type CacheEntry = Arc<OnceLock<Result<Arc<ReedSolomon>, Error>>>;

pub struct ReedSolomonCache(RwLock<LruCache<(usize, usize), CacheEntry>>);

impl ReedSolomonCache {
    pub fn new(capacity: usize) -> Self {
        Self(RwLock::new(LruCache::new(capacity)))
    }

    pub fn get(&self, data_shards: usize, parity_shards: usize) -> Result<Arc<ReedSolomon>, Error> {
        let key = (data_shards, parity_shards);
        let entry = self
            .0
            .read()
            .expect("cache lock poisoned")
            .peek(&key)
            .cloned();
        let entry = entry.unwrap_or_else(|| {
            let mut cache = self.0.write().expect("cache lock poisoned");
            cache.get(&key).cloned().unwrap_or_else(|| {
                let entry = Arc::new(OnceLock::new());
                cache.put(key, Arc::clone(&entry));
                entry
            })
        });

        entry
            .get_or_init(|| ReedSolomon::new(data_shards, parity_shards).map(Arc::new))
            .clone()
    }
}

impl Default for ReedSolomonCache {
    fn default() -> Self {
        Self::new(16)
    }
}
