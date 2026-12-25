#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClockId {
    Monotonic,
    Boottime,
}

impl ClockId {
    pub fn to_timens_offsets_string(&self) -> &[u8] {
        match self {
            Self::Monotonic => b"monotonic",
            Self::Boottime => b"boottime",
        }
    }
}

fn parse_offset_ns<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<u32, D::Error> {
    const MAX: u32 = 1_000_000_000;
    let val = <u32 as serde::Deserialize<'de>>::deserialize(deserializer)?;
    if val >= MAX {
        return Err(serde::de::Error::custom(format!(
            "Nanosecond offset must be less than {MAX}"
        )));
    }
    Ok(val)
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeOffset {
    pub clock_id: ClockId,
    pub offset_s: i64,
    #[serde(deserialize_with = "parse_offset_ns")]
    pub offset_ns: u32,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeNamespace {
    pub offsets: Vec<TimeOffset>,
}
