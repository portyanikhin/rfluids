use std::{
    collections::HashMap,
    hash::Hash,
    sync::{PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard},
};

#[derive(Debug)]
pub(crate) struct OutputCache<K, V>(RwLock<HashMap<K, V>>);

impl<K, V> OutputCache<K, V> {
    pub(crate) fn new() -> Self {
        Self(RwLock::new(HashMap::new()))
    }

    pub(crate) fn get_or_compute(&self, key: K, compute: impl FnOnce() -> V) -> V
    where
        K: Eq + Hash,
        V: Clone,
    {
        if let Some(cached) = self.read().get(&key) {
            return cached.clone();
        }
        let value = compute();
        self.write().entry(key).or_insert(value).clone()
    }

    pub(crate) fn get_mut(&mut self) -> &mut HashMap<K, V> {
        self.0.get_mut().unwrap_or_else(PoisonError::into_inner)
    }

    fn read(&self) -> RwLockReadGuard<'_, HashMap<K, V>> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write(&self) -> RwLockWriteGuard<'_, HashMap<K, V>> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<K: Clone, V: Clone> Clone for OutputCache<K, V> {
    fn clone(&self) -> Self {
        Self(RwLock::new(self.read().clone()))
    }
}

#[cfg(test)]
impl<K: Eq + Hash, V: PartialEq> PartialEq for OutputCache<K, V> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other) || *self.read() == *other.read()
    }
}

#[cfg(test)]
impl<K, V> OutputCache<K, V> {
    pub(crate) fn is_empty(&self) -> bool {
        self.read().is_empty()
    }

    pub(crate) fn len(&self) -> usize {
        self.read().len()
    }

    pub(crate) fn contains_key(&self, key: &K) -> bool
    where
        K: Eq + Hash,
    {
        self.read().contains_key(key)
    }
}

#[cfg(test)]
mod tests {
    use std::{
        sync::atomic::{AtomicUsize, Ordering},
        thread,
    };

    use super::*;

    #[test]
    fn get_or_compute() {
        // Given
        let sut = OutputCache::new();
        let calls = AtomicUsize::new(0);
        let compute = || 42 + calls.fetch_add(1, Ordering::Relaxed);

        // When
        let first = sut.get_or_compute("key", compute);
        let second = sut.get_or_compute("key", compute);

        // Then
        assert_eq!(first, 42);
        assert_eq!(second, 42);
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert!(!sut.is_empty());
        assert_eq!(sut.len(), 1);
        assert!(sut.contains_key(&"key"));
    }

    #[test]
    fn get_mut() {
        // Given
        let mut sut = OutputCache::new();

        // When
        sut.get_mut().insert("a", 1);

        // Then
        assert_eq!(sut.len(), 1);
        assert!(sut.contains_key(&"a"));

        // When
        sut.get_mut().clear();

        // Then
        assert!(sut.is_empty());
    }

    #[test]
    fn clone() {
        // Given
        let mut sut = OutputCache::new();
        sut.get_mut().insert("a", 1);

        // When
        let clone = sut.clone();
        sut.get_mut().clear();

        // Then
        assert!(sut.is_empty());
        assert_eq!(clone.len(), 1);
        assert!(clone.contains_key(&"a"));
    }

    #[test]
    fn eq() {
        // Given
        let mut first = OutputCache::new();
        first.get_mut().insert("a", 1);
        let second = first.clone();
        let empty = OutputCache::new();

        // Then
        assert_eq!(first, first);
        assert_eq!(first, second);
        assert_ne!(first, empty);
    }

    #[test]
    fn poisoned_lock() {
        // Given
        let mut sut = OutputCache::new();
        sut.get_mut().insert("existing", 10);
        let panic_result = thread::scope(|scope| {
            scope
                .spawn(|| {
                    let _guard = sut.0.write().unwrap();
                    panic!("poison the cache lock");
                })
                .join()
        });

        // When
        let compute = || 20;
        let existing = sut.get_or_compute("existing", compute);
        let inserted = sut.get_or_compute("new", compute);
        let len_via_mut = sut.get_mut().len();

        // Then
        assert!(panic_result.is_err());
        assert_eq!(existing, 10);
        assert_eq!(inserted, 20);
        assert_eq!(len_via_mut, 2);
    }
}
