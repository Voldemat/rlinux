#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exec {
    pub path: std::path::PathBuf,
    pub args: Vec<String>,
    pub env: std::collections::HashMap<String, String>,
}
