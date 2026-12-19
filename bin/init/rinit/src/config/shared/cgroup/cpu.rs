#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpuLimits {
    pub weight: Option<u16>,
    pub max: Option<CpuMax>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpuMax {
    #[serde(with = "humantime_serde")]
    pub quota: std::time::Duration,
    #[serde(with = "humantime_serde")]
    pub period: std::time::Duration,
}
