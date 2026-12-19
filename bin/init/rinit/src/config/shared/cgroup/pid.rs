#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PidsLimits {
    pub max: super::shared::Limit,
}
