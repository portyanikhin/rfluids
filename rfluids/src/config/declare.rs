macro_rules! declare_config {
    (
        @custom {
            $(
                $(#[$custom_meta:meta])*
                $custom_vis:vis $custom_field:ident : $custom_ty:ty $(= $custom_default:expr)? =>
                    (get: $custom_getter:expr, set: $custom_setter:expr)
            ),* $(,)?
        }
        $(
            $(#[$meta:meta])*
            $vis:vis $field:ident : $ty:ty $(= $default:expr)? => $key:ident
        ),* $(,)?
    ) => {
        /// Crate configuration state.
        ///
        /// This configuration mirrors the configuration options available in `CoolProp`.
        /// Each field corresponds directly to a `CoolProp` configuration parameter and
        /// is synchronized with the underlying `CoolProp` library when
        /// [`config::set`](crate::config::set) or [`config::update`](crate::config::update)
        /// is called. Values loaded externally by `CoolProp` from `COOLPROP_*` environment
        /// variables are not reflected here until synchronized via
        /// [`config::set`](crate::config::set) or [`config::reset`](crate::config::reset); see
        /// [Environment Variables](crate::config#environment-variables).
        ///
        /// # [`serde`](https://crates.io/crates/serde) Support
        ///
        /// Enable the `serde` feature for serialization and deserialization support.
        /// See the [module documentation](crate::config#serde-support) for details and examples.
        ///
        /// # Thread Safety
        ///
        /// The configuration is stored in a global state protected by an
        /// [`RwLock`](std::sync::RwLock). Use [`config::get`](crate::config::get) to inspect
        /// the current configuration, [`config::set`](crate::config::set) to replace it, and
        /// [`config::update`](crate::config::update) to modify selected fields in place.
        #[derive(Clone, Debug, PartialEq, bon::Builder)]
        #[builder(on(PathBuf, into))]
        #[non_exhaustive]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(default))]
        pub struct Config {
            $(
                $(#[$custom_meta])*
                $(#[builder(default = $custom_default)])?
                $custom_vis $custom_field: $custom_ty,
            )*
            $(
                $(#[$meta])*
                $(#[builder(default = $default)])?
                $vis $field: $ty,
            )*
        }

        impl Config {
            fn validate(&self) -> Result<(), crate::config::ConfigError> {
                $(
                    crate::config::validate_value(
                        crate::io::ConfigKey::$key,
                        &crate::io::ConfigValue::from(&self.$field),
                    )?;
                )*
                Ok(())
            }

            #[expect(
                clippy::float_cmp,
                reason = "exact comparison detects any changed `f64` configuration option"
            )]
            fn apply(&mut self, new: Self, force: bool) -> Result<(), crate::config::ConfigError> {
                new.validate()?;
                $(
                    if force || self.$custom_field != new.$custom_field {
                        $custom_setter(new.$custom_field);
                        self.$custom_field = $custom_getter();
                    }
                )*
                $(
                    if force || self.$field != new.$field {
                        let key = crate::io::ConfigKey::$key;
                        let value = crate::io::ConfigValue::from(&new.$field);
                        crate::native::set_config(key.as_ref(), &value).map_err(
                            |source| crate::config::ConfigError::UpdateFailed { key, source },
                        )?;
                        self.$field = new.$field;
                    }
                )*
                Ok(())
            }

            fn sync_field(&mut self, key: &str, value: &crate::io::ConfigValue<'_>) {
                $(
                    if key == crate::io::ConfigKey::$key.as_ref() {
                        if let Some(parsed) =
                            crate::config::FromConfigValue::from_config_value(value)
                        {
                            self.$field = parsed;
                        }
                        return;
                    }
                )*
            }
        }

        impl Default for Config {
            fn default() -> Self {
                Config::builder().build()
            }
        }
    };
}

pub(super) use declare_config;
