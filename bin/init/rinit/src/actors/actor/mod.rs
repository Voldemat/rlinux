pub mod cgroup;
pub mod child;
pub mod namespaces;
pub mod pipes;
pub mod seccomp;
pub mod signals;
pub mod spec;

fn build_clone3_flags(
    namespaces_conf: &crate::config::shared::namespaces::Namespaces,
    has_cgroup: bool,
) -> u64 {
    let mut flags = namespaces::build_clone3_flags(namespaces_conf) as u64
        | rinitlib::linux_raw_sys::general::CLONE_PIDFD as u64
        | rinitlib::linux_raw_sys::general::CLONE_CLEAR_SIGHAND;
    if has_cgroup {
        flags |= rinitlib::linux_raw_sys::general::CLONE_INTO_CGROUP;
    };
    flags
}

fn clone3(
    spec: &crate::config::unit::UnitSpec,
    cgroup_fd: Option<std::os::fd::OwnedFd>,
) -> Result<(usize, std::os::fd::RawFd), String> {
    let mut signals_guard = signals::SignalsBlockGuard::new()
        .map_err(|e| format!("Failed to block signals: {e}"))?;
    let mut pidfd: std::ffi::c_int = -1;
    let clone_args = rinitlib::linux_raw_sys::general::clone_args {
        flags: build_clone3_flags(&spec.namespaces, cgroup_fd.is_some()),
        pidfd: &mut pidfd as *mut std::ffi::c_int as u64,
        exit_signal: rinitlib::linux_raw_sys::general::SIGCHLD as u64,
        cgroup: cgroup_fd
            .as_ref()
            .map(|fd| std::os::fd::AsRawFd::as_raw_fd(fd) as u64)
            .unwrap_or(0),
        child_tid: 0,
        parent_tid: 0,
        stack: 0,
        stack_size: 0,
        tls: 0,
        set_tid: 0,
        set_tid_size: 0,
    };
    let pid = unsafe {
        rinitlib::syscalls::syscall2(
            rinitlib::syscalls::Sysno::clone3,
            &clone_args as *const _ as usize,
            std::mem::size_of::<rinitlib::linux_raw_sys::general::clone_args>(),
        )
    }
    .map_err(|e| format!("Failed to invoke clone3 syscall: {e}"))?;
    if pid == 0 {
        signals_guard.disable_reset();
    }
    Ok((pid, pidfd as std::os::fd::RawFd))
}

pub async fn main(
    ctx: crate::context::Context,
    unit: crate::config::unit::Unit,
) -> Result<(), String> {
    let (pipes, pid_n, _) = {
        let s = spec::create_spec(&ctx, &unit).await?;
        let (pid_n, pidfd_n) = clone3(&unit.spec, s.cgroup_fd)?;

        let fprog = s.seccomp.as_ref().map(|bpf| {
            rinitlib::linux_raw_sys::ptrace::sock_fprog {
                len: bpf.len() as u16,
                filter: bpf.as_ptr()
                    as *mut rinitlib::linux_raw_sys::ptrace::sock_filter,
            }
        });
        if pid_n == 0 {
            child::main(
                s.exec_args,
                s.pipes,
                s.devnull_read_fd,
                unit.spec.namespaces.time.is_some(),
                fprog
                    .as_ref()
                    .map(|p| p as *const _ as *const std::ffi::c_void),
            )
        }
        let pidfd = unsafe {
            <std::os::fd::OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(
                pidfd_n,
            )
        };
        (s.pipes, pid_n, pidfd)
    };
    let mut parent_ends = pipes.into_parent_ends()?;

    if tokio::io::AsyncReadExt::read(
        &mut parent_ends.ready_reader,
        &mut [0u8; 1],
    )
    .await
    .map_err(|e| e.to_string())?
        == 0
    {
        return Err(format!(
            "{}: child died before ready",
            unit.name.to_string_lossy()
        ));
    }

    namespaces::time::configure(
        std::os::fd::AsFd::as_fd(&ctx.proc_fs_fd.as_ref()),
        unit.spec.namespaces.time.as_ref(),
        pid_n,
    )
    .await?;

    tokio::io::AsyncWriteExt::write_all(&mut parent_ends.go_writer, &[1])
        .await
        .map_err(|e| e.to_string())?;

    let mut e: [u8; 4] = [0; 4];
    let status =
        tokio::io::AsyncReadExt::read(&mut parent_ends.err_reader, &mut e)
            .await
            .map_err(|e| e.to_string())?;
    match status {
        0 => ctx.logger.lock().await.info(&format!(
            "{}: started pid {pid_n}",
            unit.name.to_string_lossy()
        )),
        4 => {
            return Err(format!(
                "{}: child setup/exec failed: {}",
                unit.name.to_string_lossy(),
                std::io::Error::from_raw_os_error(i32::from_ne_bytes(e))
            ));
        }
        n => {
            return Err(format!(
                "{}: bad err pipe length {n}",
                unit.name.to_string_lossy()
            ));
        }
    };
    let mut buf_reader =
        tokio::io::BufReader::with_capacity(8000, parent_ends.logs_reader);
    let mut line_buffer = Vec::new();
    while tokio::io::AsyncBufReadExt::read_until(
        &mut tokio::io::AsyncReadExt::take(&mut buf_reader, 8000),
        b'\n',
        &mut line_buffer,
    )
    .await
    .map_err(|e| e.to_string())?
        != 0
    {
        ctx.logger.lock().await.info(&format!(
            "[{}] {}",
            unit.name.to_string_lossy(),
            String::from_utf8_lossy(&line_buffer)
        ));
        line_buffer.clear();
    }
    ctx.logger
        .lock()
        .await
        .info(&format!("[{}] exited", unit.name.to_string_lossy()));
    Ok(())
}
