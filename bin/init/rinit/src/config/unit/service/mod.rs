use crate::config::shared::{
    cgroup::Cgroup, exec::Exec, namespaces::Namespaces, seccomp::Seccomp,
};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub exec: Exec,
    pub chroot: Option<std::path::PathBuf>,
    pub cgroup: Cgroup,
    pub seccomp: Seccomp,
    pub namespaces: Namespaces,
}
