use std::fmt::Debug;

mod private {
    pub trait Sealed {}

    impl Sealed for super::Defined {}

    impl Sealed for super::Undefined {}
}

/// Thermodynamic state variant.
///
/// This trait is sealed and cannot be implemented outside of `rfluids`.
///
/// ```compile_fail,E0277
/// use rfluids::StateVariant;
///
/// #[derive(Debug)]
/// struct CustomState;
///
/// impl StateVariant for CustomState {}
/// ```
pub trait StateVariant: private::Sealed + Debug {}

impl StateVariant for Defined {}

impl StateVariant for Undefined {}

/// A marker that determines the _presence_ of a defined thermodynamic state.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Defined;

/// A marker that determines the _absence_ of a defined thermodynamic state.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Undefined;

#[cfg(test)]
mod tests {
    use std::{collections::HashSet, hash::Hash};

    use static_assertions::assert_impl_all;

    use super::*;

    assert_impl_all!(
        Defined: StateVariant,
        Clone,
        Copy,
        Debug,
        Default,
        Eq,
        Hash,
        PartialEq,
        Send,
        Sync,
    );
    assert_impl_all!(
        Undefined: StateVariant,
        Clone,
        Copy,
        Debug,
        Default,
        Eq,
        Hash,
        PartialEq,
        Send,
        Sync,
    );

    fn assert_marker<T: StateVariant + Clone + Copy + Default + Eq + Hash>(expected_debug: &str) {
        // Given
        let marker = T::default();
        let copied = marker;

        // Then
        assert_eq!(marker, copied);
        assert_eq!(format!("{marker:?}"), expected_debug);
        assert_eq!(HashSet::from([marker, copied]).len(), 1);
    }

    #[test]
    fn defined_traits() {
        assert_marker::<Defined>("Defined");
    }

    #[test]
    fn undefined_traits() {
        assert_marker::<Undefined>("Undefined");
    }
}
