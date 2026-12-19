pub mod cgroup;
pub mod ipc;
pub mod mount;
pub mod net;
pub mod pid;
pub mod time;
pub mod user;
pub mod uts;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Namespaces {
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub mount: Option<mount::MountNamespace>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub net: Option<net::NetNamespace>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub pid: Option<pid::PidNamespace>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub ipc: Option<ipc::IpcNamespace>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub uts: Option<uts::UtsNamespace>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub user: Option<user::UserNamespace>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub cgroup: Option<cgroup::CgroupNamespace>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub time: Option<time::TimeNamespace>,
}
