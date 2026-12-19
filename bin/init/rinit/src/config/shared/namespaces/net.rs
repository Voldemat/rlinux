#[derive(Debug, serde::Deserialize)]
pub enum VethEndAddr {
    CIDR(cidr::IpCidr),
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VethEndConf {
    pub addr: cidr::IpCidr,
    pub name: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VethInterfaceSpec {
    pub host: VethEndConf,
    pub local: VethEndConf,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", content = "spec", rename_all = "lowercase")]
pub enum InterfaceSpec {
    Veth(VethInterfaceSpec),
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interface {
    pub name: String,
    #[serde(flatten)]
    pub spec: InterfaceSpec,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetNamespace {
    pub interfaces: Vec<Interface>,
}
