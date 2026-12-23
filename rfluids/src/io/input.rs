/// Keyed input.
///
/// Create instances via the constructors on [`FluidInput`](crate::io::FluidInput) or
/// [`HumidAirInput`](crate::io::HumidAirInput), which ensure valid parameter keys and input
/// invariants.
///
/// # Examples
///
/// ```
/// use rfluids::prelude::*;
///
/// let pressure = FluidInput::pressure(101_325.0);
/// assert_eq!(pressure.key(), FluidParam::P);
/// assert_eq!(pressure.value(), 101_325.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Input<T: Copy> {
    key: T,
    value: f64,
}

impl<T: Copy> Input<T> {
    pub(crate) const fn new(key: T, value: f64) -> Self {
        Self { key, value }
    }

    /// Specified key.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let pressure = FluidInput::pressure(101_325.0);
    /// assert_eq!(pressure.key(), FluidParam::P);
    /// ```
    #[must_use]
    pub const fn key(&self) -> T {
        self.key
    }

    /// Specified value **\[SI units\]**.
    ///
    /// # Examples
    ///
    /// ```
    /// use rfluids::prelude::*;
    ///
    /// let pressure = FluidInput::pressure(101_325.0);
    /// assert_eq!(pressure.value(), 101_325.0);
    /// ```
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }
}
