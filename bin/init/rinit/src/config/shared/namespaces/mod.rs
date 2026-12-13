pub mod shared;
pub mod mount;
pub mod net;
pub mod pid;

#[derive(Debug, serde::Deserialize)]
pub struct Namespaces {
    #[serde(deserialize_with = "shared::false_or_map")]
    pub mount: Option<mount::MountNamespace>,
    #[serde(deserialize_with = "shared::false_or_map")]
    pub net: Option<net::NetNamespace>,
}

