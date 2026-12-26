use crate::actors::actor::cgroup::utils;

pub async fn configure(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    path: String,
    conf: &crate::config::shared::cgroup::io::IoLimits,
) -> std::io::Result<()> {
    Ok(())
}
