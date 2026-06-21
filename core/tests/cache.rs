use std::{sync::Arc, thread};

use core::ReedSolomonCache;

#[test]
fn concurrent_get_returns_the_same_cached_codec() {
    let cache = Arc::new(ReedSolomonCache::default());
    let left_cache = Arc::clone(&cache);
    let right_cache = Arc::clone(&cache);

    let left = thread::spawn(move || left_cache.get(40, 160).unwrap());
    let right = thread::spawn(move || right_cache.get(40, 160).unwrap());

    assert!(Arc::ptr_eq(&left.join().unwrap(), &right.join().unwrap()));
}
