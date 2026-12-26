pub fn build_subtree_control_string(
    conf: &crate::config::shared::cgroup::Cgroup,
) -> String {
    let mut parts = Vec::<&str>::new();
    if conf.cpu.is_some() {
        parts.push("+cpu");
    };
    if conf.cpuset.is_some() {
        parts.push("+cpuset");
    };
    if conf.pids.is_some() {
        parts.push("+pids");
    };
    if conf.memory.is_some() {
        parts.push("+memory");
    };
    if conf.io.is_some() {
        parts.push("+io");
    };
    parts.join(" ")
}

pub async fn cg_write(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    path: impl AsRef<std::path::Path>,
    value: impl AsRef<[u8]>,
) -> std::io::Result<()> {
    let fd = rinitlib::openat(
        cgroup_fs_fd,
        &std::ffi::CString::new(path.as_ref().to_string_lossy().to_string())?,
        rinitlib::linux_raw_sys::general::O_WRONLY,
    )
    .map_err(|e| {
        std::io::Error::new(
            e.kind(),
            format!("Failed to open file {}: {e}", path.as_ref().display()),
        )
    })?;
    let mut file = tokio::fs::File::from(fd);
    tokio::io::AsyncWriteExt::write_all(&mut file, value.as_ref()).await?;
    tokio::io::AsyncWriteExt::flush(&mut file).await?;
    Ok(())
}

pub async fn cg_read(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    path: &str,
) -> std::io::Result<String> {
    let fd = rinitlib::openat(
        cgroup_fs_fd,
        &std::ffi::CString::new(path)?,
        rinitlib::linux_raw_sys::general::O_RDONLY,
    )?;
    let mut value = String::new();
    tokio::io::AsyncReadExt::read_to_string(
        &mut tokio::fs::File::from(fd),
        &mut value,
    )
    .await?;
    Ok(value)
}

pub async fn validate_available_controllers(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    conf: &crate::config::shared::cgroup::Cgroup,
) -> Result<(), String> {
    let available_controllers_string =
        cg_read(cgroup_fs_fd, "cgroup.controllers")
            .await
            .map_err(|e| format!("Failed to read cgroup.controllers: {e}"))?;
    let available_controllers = available_controllers_string
        .split_whitespace()
        .collect::<Vec<_>>();
    let missing = [
        ("cpu", conf.cpu.is_some()),
        ("cpuset", conf.cpuset.is_some()),
        ("io", conf.io.is_some()),
        ("memory", conf.memory.is_some()),
        ("pids", conf.pids.is_some()),
    ]
    .into_iter()
    .filter(|(name, required)| {
        *required && !available_controllers.contains(name)
    })
    .map(|(name, _)| name)
    .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(format!(
            "cgroup controllers not available in kernel: {}",
            missing.join(", ")
        ));
    }
    Ok(())
}
