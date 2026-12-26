pub fn false_or_map<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: serde::de::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    struct V<T>(std::marker::PhantomData<T>);

    impl<'de, T: serde::Deserialize<'de>> serde::de::Visitor<'de> for V<T> {
        type Value = Option<T>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("`false` or a map")
        }

        fn visit_bool<E: serde::de::Error>(
            self,
            b: bool,
        ) -> Result<Self::Value, E> {
            if b {
                Err(E::invalid_value(serde::de::Unexpected::Bool(true), &self))
            } else {
                Ok(None)
            }
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            map: A,
        ) -> Result<Self::Value, A::Error> {
            T::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                .map(Some)
        }

        // optional: also accept `key:` (null) / missing as None
        fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
    }

    d.deserialize_any(V(std::marker::PhantomData))
}

pub fn cstring<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<std::ffi::CString, D::Error> {
    let s = <String as serde::Deserialize>::deserialize(d)?;
    std::ffi::CString::new(s).map_err(serde::de::Error::custom)
}
