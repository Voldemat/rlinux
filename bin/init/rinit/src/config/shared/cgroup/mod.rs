pub mod cpu;
pub mod cpuset;
pub mod memory;
pub mod pid;
pub mod io;
pub mod shared;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cgroup {
    pub cpu: Option<cpu::CpuLimits>,
    pub cpuset: Option<cpuset::CpusetLimits>,
    pub memory: Option<memory::MemoryLimits>,
    pub pids: Option<pid::PidsLimits>,
    pub io: Option<io::IoLimits>,
}

