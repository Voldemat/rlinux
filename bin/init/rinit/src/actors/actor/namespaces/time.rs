pub async fn configure(
    proc_fs_fd: std::os::fd::BorrowedFd<'_>,
    conf: Option<&crate::config::shared::namespaces::time::TimeNamespace>,
    pid_n: usize,
) -> Result<(), String> {
    let Some(conf) = conf else {
        return Ok(());
    };
    let mut write_buffer = Vec::<u8>::new();
    for offset in &conf.offsets {
        write_buffer.extend(offset.clock_id.to_timens_offsets_string());
        write_buffer.push(b' ');
        write_buffer.extend(offset.offset_s.to_string().as_bytes());
        write_buffer.push(b' ');
        write_buffer.extend(offset.offset_ns.to_string().as_bytes());
        write_buffer.push(b'\n');
    }
    let mut timens_offsets_file = tokio::fs::File::from_std(
        rinitlib::openat(
            proc_fs_fd,
            &std::ffi::CString::new(format!("{}/timens_offsets", pid_n))
                .unwrap(),
            rinitlib::linux_raw_sys::general::O_WRONLY,
        )
        .map_err(|e| format!("Failed to open timens_offsets file: {e}"))?
        .into(),
    );
    tokio::io::AsyncWriteExt::write_all(
        &mut timens_offsets_file,
        &write_buffer,
    )
    .await
    .map_err(|e| {
        format!(
            "Failed to write to timens_offsets file for pid {}: {}",
            pid_n, e
        )
    })?;
    tokio::io::AsyncWriteExt::flush(&mut timens_offsets_file)
        .await
        .map_err(|e| {
            format!(
                "Failed to flush timens_offsets file for pid {}: {}",
                pid_n, e
            )
        })?;

    Ok(())
}
