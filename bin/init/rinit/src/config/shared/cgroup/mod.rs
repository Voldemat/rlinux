pub mod cpu;
pub mod cpuset;
pub mod io;
pub mod memory;
pub mod pid;
pub mod shared;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cgroup {
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub cpu: Option<cpu::CpuLimits>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub cpuset: Option<cpuset::CpusetLimits>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub memory: Option<memory::MemoryLimits>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub pids: Option<pid::PidsLimits>,
    #[serde(deserialize_with = "super::utils::false_or_map")]
    pub io: Option<io::IoLimits>,
}
