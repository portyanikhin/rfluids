use std::{
    borrow::Cow,
    fmt::{self, Display, Formatter},
    marker::PhantomData,
    str::FromStr,
};

use serde::de::{self, Deserialize, Deserializer, Visitor};

pub(crate) struct FieldKey<'de>(Cow<'de, str>);

impl FieldKey<'_> {
    pub(crate) fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl<'de> Deserialize<'de> for FieldKey<'de> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FieldKeyVisitor;

        impl<'de> Visitor<'de> for FieldKeyVisitor {
            type Value = FieldKey<'de>;

            fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
                formatter.write_str("a field name")
            }

            fn visit_borrowed_str<E>(self, value: &'de str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(FieldKey(Cow::Borrowed(value)))
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(FieldKey(Cow::Owned(value.to_owned())))
            }

            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(FieldKey(Cow::Owned(value)))
            }
        }

        deserializer.deserialize_identifier(FieldKeyVisitor)
    }
}

pub(crate) fn deserialize_from_str<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: FromStr,
    T::Err: Display,
    D: Deserializer<'de>,
{
    struct StrVisitor<T>(PhantomData<T>);

    impl<T> Visitor<'_> for StrVisitor<T>
    where
        T: FromStr,
        T::Err: Display,
    {
        type Value = T;

        fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
            formatter.write_str("a string")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
            E: de::Error,
        {
            T::from_str(value).map_err(E::custom)
        }
    }

    deserializer.deserialize_str(StrVisitor(PhantomData))
}

macro_rules! impl_serde_str {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl serde::Serialize for $ty {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: serde::Serializer,
                {
                    serializer.serialize_str(self.as_ref())
                }
            }

            impl<'de> serde::Deserialize<'de> for $ty {
                fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
                where
                    D: serde::Deserializer<'de>,
                {
                    crate::serde::deserialize_from_str(deserializer)
                }
            }
        )+
    };
}

pub(crate) use impl_serde_str;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_key_borrowed() {
        // When
        let res: FieldKey<'_> = serde_json::from_str(r#""kind""#).unwrap();

        // Then
        assert!(matches!(res.0, Cow::Borrowed("kind")));
        assert_eq!(res.as_str(), "kind");
    }

    #[test]
    fn field_key_owned() {
        // When
        let res: FieldKey<'_> = serde_json::from_str(r#""\u006bind""#).unwrap();

        // Then
        assert!(matches!(res.0, Cow::Owned(_)));
        assert_eq!(res.as_str(), "kind");
    }

    #[test]
    fn field_key_from_value() {
        // When
        let res = FieldKey::deserialize(serde_json::json!("kind")).unwrap();

        // Then
        assert!(matches!(res.0, Cow::Owned(_)));
        assert_eq!(res.as_str(), "kind");
    }

    #[test]
    fn field_key_invalid_type() {
        // When
        let err = serde_json::from_str::<FieldKey<'_>>("42").err().unwrap();

        // Then
        assert!(err.to_string().contains("a field name"));
    }
}
