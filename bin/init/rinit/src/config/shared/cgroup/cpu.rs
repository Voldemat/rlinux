#[derive(Debug, serde::Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct CpuLimits {
    #[serde(deserialize_with = "Option::deserialize")]
    pub weight: Option<u16>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub max: Option<CpuMax>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub uclamp: Option<CpuUclamp>,
    pub idle: bool,
}

impl<'de> serde::Deserialize<'de> for CpuLimits {
    fn deserialize<D: serde::Deserializer<'de>>(
        d: D,
    ) -> Result<Self, D::Error> {
        let v = CpuLimits::deserialize(d)?;
        if let Some(_) = v.weight
            && v.idle
        {
            return Err(<D::Error as serde::de::Error>::custom(
                "Cannot use weight while idle is true, either remove weight \
                 or set idle to false",
            ));
        }
        Ok(v)
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpuUclamp {
    #[serde(deserialize_with = "Option::deserialize")]
    pub min: Option<f32>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub max: Option<f32>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct CpuMax {
    #[serde(with = "humantime_serde")]
    pub quota: std::time::Duration,
    #[serde(with = "humantime_serde")]
    pub period: std::time::Duration,
    #[serde(with = "humantime_serde")]
    pub burst: Option<std::time::Duration>,
}

impl<'de> serde::Deserialize<'de> for CpuMax {
    fn deserialize<D: serde::Deserializer<'de>>(
        d: D,
    ) -> Result<Self, D::Error> {
        let v = CpuMax::deserialize(d)?;
        if let Some(burst) = v.burst
            && burst > v.quota
        {
            return Err(<D::Error as serde::de::Error>::custom(format!(
                "cpu.max burst {:?} must be <= quota {:?}",
                burst, v.quota
            )));
        }
        Ok(v)
    }
}
