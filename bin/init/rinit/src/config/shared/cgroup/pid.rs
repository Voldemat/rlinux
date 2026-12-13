#[derive(Debug, serde::Deserialize)]
pub struct PidsLimits {
    pub max: super::shared::Limit,
}

