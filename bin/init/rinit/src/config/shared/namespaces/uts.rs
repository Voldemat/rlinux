#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UtsNamespace {
    pub hostname: String,
    pub domainname: String,
}
