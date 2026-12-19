#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdMap {
    pub host_first_id: u32,
    pub local_first_id: u32,
    pub size: u32,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserNamespace {
    pub uid_map: IdMap,
    pub gid_map: IdMap,
}
