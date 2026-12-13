use crate::config::shared::{
    cgroup::Cgroup, namespaces::Namespaces, seccomp::Seccomp,
};

#[derive(Debug, serde::Deserialize)]
pub struct Service {
    pub chroot: std::path::PathBuf,
    pub cgroup: Cgroup,
    pub seccomp: Seccomp,
    pub namespaces: Namespaces,
}
