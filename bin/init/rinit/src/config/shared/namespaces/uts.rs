#[derive(Debug, serde::Deserialize)]
pub struct UtsNamespace {
    pub hostname: String,
    pub domainname: String,
}
