use crate::config::shared::{
    cgroup::Cgroup, exec::Exec, namespaces::Namespaces, seccomp::Seccomp,
};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitSpec {
    pub exec: Exec,
    pub chroot: Option<std::path::PathBuf>,
    pub cgroup: Option<Cgroup>,
    pub seccomp: Option<Seccomp>,
    pub namespaces: Namespaces,
}

#[derive(Debug, serde::Deserialize)]
pub struct Unit {
    pub name: String,
    pub spec: UnitSpec,
}
