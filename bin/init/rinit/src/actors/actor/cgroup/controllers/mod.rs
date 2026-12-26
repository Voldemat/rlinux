pub mod cpu;
pub mod memory;
pub mod pids;
pub mod cpuset;
pub mod io;

pub async fn configure(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    conf: &crate::config::shared::cgroup::Cgroup,
    cgroup_path: &std::path::Path,
) -> std::io::Result<()> {
    let (_, results) = unsafe {
        async_scoped::TokioScope::scope_and_collect(|scope| {
            if let Some(c_cpu) = &conf.cpu {
                scope.spawn(cpu::configure(
                    cgroup_fs_fd,
                    cgroup_path.join("cpu").to_string_lossy().to_string(),
                    c_cpu,
                ));
            };
            if let Some(c_memory) = &conf.memory {
                scope.spawn(memory::configure(
                    cgroup_fs_fd,
                    cgroup_path.join("memory").to_string_lossy().to_string(),
                    c_memory,
                ));
            };
            if let Some(c_pids) = &conf.pids {
                scope.spawn(pids::configure(
                    cgroup_fs_fd,
                    cgroup_path.join("pids").to_string_lossy().to_string(),
                    c_pids,
                ));
            };
            if let Some(c_cpuset) = &conf.cpuset {
                scope.spawn(cpuset::configure(
                    cgroup_fs_fd,
                    cgroup_path.join("cpuset").to_string_lossy().to_string(),
                    c_cpuset,
                ));
            };
            if let Some(c_io) = &conf.io {
                scope.spawn(io::configure(
                    cgroup_fs_fd,
                    cgroup_path.join("io").to_string_lossy().to_string(),
                    c_io,
                ));
            };
        })
        .await
    };
    results
        .into_iter()
        .flatten()
        .collect::<std::io::Result<()>>()
}
