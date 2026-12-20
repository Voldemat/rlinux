#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryLimits {
    pub low: Option<super::shared::Limit>,
    pub high: Option<super::shared::Limit>,
    pub max: Option<super::shared::Limit>,
    pub min: Option<super::shared::Limit>,
    pub swap_max: Option<super::shared::Limit>,
    pub swap_high: Option<super::shared::Limit>,
    pub zswap_max: Option<super::shared::Limit>,
    pub zswap_writeback: Option<bool>,
    #[serde(default)]
    pub oom_group: bool,
}
