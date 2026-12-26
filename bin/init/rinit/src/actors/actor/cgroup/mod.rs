pub mod controllers;
pub mod utils;

pub async fn create_cgroup(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    service_name: &std::ffi::CStr,
    conf: &crate::config::shared::cgroup::Cgroup,
) -> Result<std::os::fd::OwnedFd, std::io::Error> {
    utils::validate_available_controllers(cgroup_fs_fd, conf)
        .await
        .map_err(|e| std::io::Error::other(e))?;
    let subtree_control = utils::build_subtree_control_string(conf);
    utils::cg_write(cgroup_fs_fd, "cgroup.subtree_control", &subtree_control)
        .await?;

    let service_slug = unsafe {
        std::ffi::CString::from_vec_with_nul_unchecked(
            service_name
                .to_bytes()
                .iter()
                .map(|b| if *b == b'.' { b'/' } else { *b })
                .chain(std::iter::once(b'\0'))
                .collect::<Vec<u8>>(),
        )
    };
    let cgroup_path =
        std::path::PathBuf::from(service_name.to_string_lossy().to_string());
    rinitlib::mkdirat(cgroup_fs_fd, &service_slug, 0o755).map_err(|e| {
        std::io::Error::other(format!("Failed to make a cgroup dir: {e}"))
    })?;
    controllers::configure(cgroup_fs_fd, conf, &cgroup_path).await?;
    rinitlib::openat(
        cgroup_fs_fd,
        &service_slug,
        rinitlib::linux_raw_sys::general::O_DIRECTORY,
    )
    .map_err(|e| {
        std::io::Error::other(format!(
            "Failed to open cgroup service dir fd: {e}"
        ))
    })
}
