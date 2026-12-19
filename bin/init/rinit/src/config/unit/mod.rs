pub mod service;

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "kind", content = "spec", rename_all = "lowercase")]
pub enum UnitSpec {
    Service(service::Service),
}

#[derive(Debug, serde::Deserialize)]
pub struct Unit {
    pub name: String,
    #[serde(flatten)]
    pub spec: UnitSpec,
}
