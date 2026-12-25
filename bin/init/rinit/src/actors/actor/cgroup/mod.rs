pub mod controllers;
pub mod utils;

pub async fn create_cgroup(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    service_name: &str,
    conf: &crate::config::shared::cgroup::Cgroup,
) -> Result<std::os::fd::OwnedFd, std::io::Error> {
    let subtree_control = utils::build_subtree_control_string(conf);
    utils::cg_write(
        cgroup_fs_fd,
        "cgroup.subtree_control",
        &subtree_control,
        true,
    )
    .await?;

    let service_slug = service_name.replace(".", "/");
    let cgroup_path = std::path::PathBuf::from(&service_slug);
    let service_slug_c_string = std::ffi::CString::new(service_slug)?;
    rinitlib::mkdirat(cgroup_fs_fd, &service_slug_c_string, 0o755).map_err(
        |e| std::io::Error::other(format!("Failed to make a cgroup dir: {e}")),
    )?;
    controllers::configure(cgroup_fs_fd, conf, &cgroup_path).await?;
    rinitlib::openat(
        cgroup_fs_fd,
        &service_slug_c_string,
        rinitlib::linux_raw_sys::general::O_DIRECTORY,
    )
    .map_err(|e| {
        std::io::Error::other(format!(
            "Failed to open cgroup service dir fd: {e}"
        ))
    })
}
