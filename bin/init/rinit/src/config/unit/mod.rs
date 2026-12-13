pub mod service;

#[derive(Debug, serde::Deserialize)]
pub struct FilesystemRestartConditions {
    pub on_change: Vec<std::path::PathBuf>,
}

#[derive(Debug, serde::Deserialize)]
pub struct RestartConditions {
    pub filesystem: FilesystemRestartConditions,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "kind", content = "spec", rename_all = "lowercase")]
pub enum UnitSpec {
    Service(service::Service),
}

#[derive(Debug, serde::Deserialize)]
pub struct Unit {
    pub name: String,
    pub restart_conditions: RestartConditions,
    #[serde(flatten)]
    pub spec: UnitSpec,
}
