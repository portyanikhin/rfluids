use std::fmt::Debug;

mod private {
    pub trait Sealed {}

    impl Sealed for super::Defined {}

    impl Sealed for super::Undefined {}
}

/// Thermodynamic state variant.
///
/// This trait is sealed and cannot be implemented outside of `rfluids`.
pub trait StateVariant: private::Sealed + Debug {}

impl StateVariant for Defined {}

impl StateVariant for Undefined {}

/// A marker that determines the _presence_ of a defined thermodynamic state.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Defined;

/// A marker that determines the _absence_ of a defined thermodynamic state.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Undefined;
