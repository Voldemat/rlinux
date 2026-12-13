#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(try_from = "u16")]
pub struct Weight(pub u16);

impl TryFrom<u16> for Weight {
    type Error = String;
    fn try_from(v: u16) -> Result<Self, String> {
        if (1..=10000).contains(&v) {
            Ok(Self(v))
        } else {
            Err(format!("weight {v} out of range 1..=10000"))
        }
    }
}

/// "max" or a number; numbers may have a K/M/G/T suffix (powers of 1024).
#[derive(Debug, Clone, Copy)]
pub enum Limit {
    Max,
    Value(u64),
}

impl std::fmt::Display for Limit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Limit::Max => f.write_str("max"),
            Limit::Value(v) => write!(f, "{v}"),
        }
    }
}

impl std::str::FromStr for Limit {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        if s == "max" {
            return Ok(Limit::Max);
        }
        let (num, mul) = match s.as_bytes().last() {
            Some(b'K') => (&s[..s.len() - 1], 1u64 << 10),
            Some(b'M') => (&s[..s.len() - 1], 1 << 20),
            Some(b'G') => (&s[..s.len() - 1], 1 << 30),
            Some(b'T') => (&s[..s.len() - 1], 1 << 40),
            _ => (s, 1),
        };
        num.parse::<u64>()
            .ok()
            .and_then(|n| n.checked_mul(mul))
            .map(Limit::Value)
            .ok_or_else(|| {
                format!(
                    "invalid limit {s:?}, expected \"max\", N or N[K|M|G|T]"
                )
            })
    }
}

impl<'de> serde::Deserialize<'de> for Limit {
    fn deserialize<D: serde::Deserializer<'de>>(
        d: D,
    ) -> Result<Self, D::Error> {
        struct V;
        impl serde::de::Visitor<'_> for V {
            type Value = Limit;
            fn expecting(
                &self,
                f: &mut std::fmt::Formatter,
            ) -> std::fmt::Result {
                f.write_str("\"max\", an integer, or a size like \"256M\"")
            }
            fn visit_u64<E: serde::de::Error>(
                self,
                v: u64,
            ) -> Result<Limit, E> {
                Ok(Limit::Value(v))
            }
            fn visit_str<E: serde::de::Error>(
                self,
                v: &str,
            ) -> Result<Limit, E> {
                v.parse().map_err(E::custom)
            }
        }
        d.deserialize_any(V)
    }
}
