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
    flush: bool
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
    if flush {
        tokio::io::AsyncWriteExt::flush(&mut file).await?;
    }
    Ok(())
}
