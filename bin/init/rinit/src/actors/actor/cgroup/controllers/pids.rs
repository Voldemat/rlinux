use crate::actors::actor::cgroup::utils;

pub async fn configure(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    path: String,
    conf: &crate::config::shared::cgroup::pid::PidsLimits,
) -> std::io::Result<()> {
    utils::cg_write(cgroup_fs_fd, path + ".max", conf.max.to_string(), false)
        .await
}
