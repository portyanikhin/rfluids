use std::{
    collections::HashMap,
    hash::Hash,
    sync::{
        PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard,
        atomic::{AtomicU8, AtomicU64, Ordering},
    },
};

use crate::io::{FluidParam, FluidTrivialParam, HumidAirParam};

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

    #[cfg(test)]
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

/// Key that can be mapped to a dense cache slot.
pub(crate) trait DenseKey: Copy {
    /// Number of slots required by this key type.
    const LEN: usize;

    /// Returns the cache slot for this key.
    fn slot(self) -> usize;
}

impl DenseKey for FluidParam {
    const LEN: usize = 67;

    fn slot(self) -> usize {
        usize::from(u8::from(self) - 19)
    }
}

impl DenseKey for FluidTrivialParam {
    const LEN: usize = 28;

    fn slot(self) -> usize {
        let value = u8::from(self);
        if value <= 18 { usize::from(value - 1) } else { usize::from(value - 57) }
    }
}

impl DenseKey for HumidAirParam {
    const LEN: usize = 21;

    fn slot(self) -> usize {
        self as usize
    }
}

const EMPTY: u8 = 0;
const VALUE: u8 = 1;
const ERROR: u8 = 2;

/// Dense cache of successful outputs backed by atomics, with a fallback map for errors.
#[derive(Debug)]
pub(crate) struct DenseOutputCache<K: DenseKey, E> {
    states: Box<[AtomicU8]>,
    values: Box<[AtomicU64]>,
    errors: RwLock<HashMap<K, E>>,
}

impl<K: DenseKey, E> DenseOutputCache<K, E> {
    pub(crate) fn new() -> Self {
        Self {
            states: (0..K::LEN)
                .map(|_| AtomicU8::new(EMPTY))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            values: (0..K::LEN).map(|_| AtomicU64::new(0)).collect::<Vec<_>>().into_boxed_slice(),
            errors: RwLock::new(HashMap::new()),
        }
    }

    pub(crate) fn get_or_compute(
        &self,
        key: K,
        compute: impl FnOnce() -> Result<f64, E>,
    ) -> Result<f64, E>
    where
        K: Eq + Hash,
        E: Clone,
    {
        let slot = key.slot();
        match self.states[slot].load(Ordering::Acquire) {
            VALUE => {
                let bits = self.values[slot].load(Ordering::Relaxed);
                return Ok(f64::from_bits(bits));
            }
            ERROR => {
                if let Some(error) =
                    self.errors.read().unwrap_or_else(PoisonError::into_inner).get(&key)
                {
                    return Err(error.clone());
                }
            }
            _ => {}
        }
        match compute() {
            Ok(value) => {
                self.values[slot].store(value.to_bits(), Ordering::Relaxed);
                self.states[slot].store(VALUE, Ordering::Release);
                Ok(value)
            }
            Err(error) => {
                let cached = {
                    let mut errors = self.errors.write().unwrap_or_else(PoisonError::into_inner);
                    errors.entry(key).or_insert_with(|| error.clone()).clone()
                };
                self.states[slot].store(ERROR, Ordering::Release);
                Err(cached)
            }
        }
    }

    pub(crate) fn clear(&mut self) {
        for state in &mut self.states {
            *state.get_mut() = EMPTY;
        }
        self.errors.get_mut().unwrap_or_else(PoisonError::into_inner).clear();
    }

    pub(crate) fn insert(&mut self, key: K, value: Result<f64, E>)
    where
        K: Eq + Hash,
    {
        let slot = key.slot();
        match value {
            Ok(value) => {
                let errors = self.errors.get_mut().unwrap_or_else(PoisonError::into_inner);
                if !errors.is_empty() {
                    errors.remove(&key);
                }
                self.values[slot].store(value.to_bits(), Ordering::Relaxed);
                self.states[slot].store(VALUE, Ordering::Release);
            }
            Err(error) => {
                self.errors.get_mut().unwrap_or_else(PoisonError::into_inner).insert(key, error);
                self.states[slot].store(ERROR, Ordering::Release);
            }
        }
    }
}

impl<K: DenseKey, E: Clone> Clone for DenseOutputCache<K, E> {
    fn clone(&self) -> Self {
        let states = self
            .states
            .iter()
            .map(|state| AtomicU8::new(state.load(Ordering::Acquire)))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let values = self
            .values
            .iter()
            .map(|value| AtomicU64::new(value.load(Ordering::Relaxed)))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let errors =
            RwLock::new(self.errors.read().unwrap_or_else(PoisonError::into_inner).clone());
        Self { states, values, errors }
    }
}

#[cfg(test)]
impl<K: DenseKey + Eq + Hash, E: PartialEq> PartialEq for DenseOutputCache<K, E> {
    fn eq(&self, other: &Self) -> bool {
        if std::ptr::eq(self, other) {
            return true;
        }
        for slot in 0..K::LEN {
            let lhs = self.states[slot].load(Ordering::Acquire);
            let rhs = other.states[slot].load(Ordering::Acquire);
            if lhs != rhs {
                return false;
            }
            if lhs == VALUE {
                let lhs = f64::from_bits(self.values[slot].load(Ordering::Relaxed));
                let rhs = f64::from_bits(other.values[slot].load(Ordering::Relaxed));
                if lhs != rhs {
                    return false;
                }
            }
        }
        *self.errors.read().unwrap_or_else(PoisonError::into_inner)
            == *other.errors.read().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
impl<K: DenseKey, E> DenseOutputCache<K, E> {
    pub(crate) fn is_empty(&self) -> bool {
        self.states.iter().all(|state| state.load(Ordering::Acquire) == EMPTY)
    }

    pub(crate) fn len(&self) -> usize {
        self.states.iter().filter(|state| state.load(Ordering::Acquire) != EMPTY).count()
    }

    pub(crate) fn contains_key(&self, key: &K) -> bool {
        self.states[key.slot()].load(Ordering::Acquire) != EMPTY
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

    mod dense {
        use std::collections::HashSet;

        use strum::IntoEnumIterator;

        use super::*;

        #[test]
        fn key_slots() {
            let fluid_slots = FluidParam::iter().map(DenseKey::slot).collect::<HashSet<_>>();
            let trivial_slots =
                FluidTrivialParam::iter().map(DenseKey::slot).collect::<HashSet<_>>();

            assert_eq!(fluid_slots.len(), FluidParam::iter().count());
            assert!(fluid_slots.iter().all(|&slot| slot < FluidParam::LEN));
            assert_eq!(trivial_slots.len(), FluidTrivialParam::iter().count());
            assert!(trivial_slots.iter().all(|&slot| slot < FluidTrivialParam::LEN));
            assert!((HumidAirParam::Z.slot()) < HumidAirParam::LEN);
        }

        #[test]
        fn get_or_compute_caches_value_and_error() {
            // Given
            let sut = DenseOutputCache::<FluidParam, &'static str>::new();
            let calls = AtomicUsize::new(0);
            let compute_ok = || {
                calls.fetch_add(1, Ordering::Relaxed);
                Ok(42.0)
            };
            let compute_err = || {
                calls.fetch_add(1, Ordering::Relaxed);
                Err("failure")
            };

            // When
            let first = sut.get_or_compute(FluidParam::P, compute_ok);
            let second = sut.get_or_compute(FluidParam::P, compute_ok);
            let first_err = sut.get_or_compute(FluidParam::T, compute_err);
            let second_err = sut.get_or_compute(FluidParam::T, compute_err);

            // Then
            assert_eq!(first, Ok(42.0));
            assert_eq!(second, Ok(42.0));
            assert_eq!(first_err, Err("failure"));
            assert_eq!(second_err, Err("failure"));
            assert_eq!(calls.load(Ordering::Relaxed), 2);
            assert!(!sut.is_empty());
            assert_eq!(sut.len(), 2);
            assert!(sut.contains_key(&FluidParam::P));
            assert!(sut.contains_key(&FluidParam::T));
        }

        #[test]
        fn insert_clear_clone_and_eq() {
            // Given
            let mut sut = DenseOutputCache::<FluidParam, &'static str>::new();

            // When
            sut.insert(FluidParam::Phase, Ok(f64::NAN));
            let nan = sut
                .get_or_compute(FluidParam::Phase, || panic!("cached NaN should be reused"))
                .unwrap();
            sut.insert(FluidParam::Phase, Ok(5.0));
            sut.insert(FluidParam::P, Err("failure"));
            let clone = sut.clone();

            // Then
            assert!(nan.is_nan());
            assert!(sut.contains_key(&FluidParam::Phase));
            assert!(sut.contains_key(&FluidParam::P));
            assert_eq!(sut.len(), 2);
            assert_eq!(sut, clone);
            assert_eq!(
                sut.get_or_compute(FluidParam::P, || panic!("cached error should be reused")),
                Err("failure")
            );
            assert_eq!(
                sut.get_or_compute(FluidParam::Phase, || panic!("cached value should be reused")),
                Ok(5.0)
            );

            // When
            sut.insert(FluidParam::P, Ok(1.0));
            sut.clear();

            // Then
            assert!(sut.is_empty());
            assert_ne!(sut, clone);
        }

        #[test]
        fn poisoned_errors_lock() {
            // Given
            let mut sut = DenseOutputCache::<FluidParam, &'static str>::new();
            sut.insert(FluidParam::P, Err("failure"));
            let panic_result = thread::scope(|scope| {
                scope
                    .spawn(|| {
                        let _guard = sut.errors.write().unwrap();
                        panic!("poison the dense cache error lock");
                    })
                    .join()
            });

            // When
            let res = sut.get_or_compute(FluidParam::P, || Ok(1.0));

            // Then
            assert!(panic_result.is_err());
            assert_eq!(res, Err("failure"));
        }
    }
}
