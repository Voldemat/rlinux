pub mod cgroup;
pub mod child;
pub mod namespaces;
pub mod pipes;
pub mod seccomp;
pub mod signals;

fn build_seccomp(
    conf: Option<&crate::config::shared::seccomp::Seccomp>,
) -> Result<Option<seccompiler::BpfProgram>, String> {
    conf.map(|seccomp| {
        seccomp::build_program(seccomp)
            .map_err(|e| format!("Failed to build seccomp program: {e}"))
    })
    .transpose()
}

async fn build_cgroup(
    ctx: &crate::context::Context,
    unit_name: &str,
    conf: Option<&crate::config::shared::cgroup::Cgroup>,
) -> Result<Option<std::os::fd::OwnedFd>, String> {
    let result =
        futures::future::OptionFuture::from(conf.map(async |cgroup| {
            cgroup::create_cgroup(unit_name, cgroup)
                .await
                .map_err(|e| e.to_string())
        }))
        .await
        .transpose()?;
    if result.is_some() {
        ctx.logger.lock().await.info("Created cgroup");
    };
    Ok(result)
}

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
    service: &crate::config::unit::service::Service,
    cgroup_fd: Option<std::os::fd::OwnedFd>,
) -> Result<std::os::fd::RawFd, String> {
    let mut signals_guard = signals::SignalsBlockGuard::new()
        .map_err(|e| format!("Failed to block signals: {e}"))?;
    let mut pidfd: std::ffi::c_int = -1;
    let clone_args = rinitlib::linux_raw_sys::general::clone_args {
        flags: build_clone3_flags(&service.namespaces, cgroup_fd.is_some()),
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
    Ok(pid as std::os::fd::RawFd)
}

pub async fn main(
    ctx: crate::context::Context,
    config: crate::config::unit::Unit,
) -> Result<(), String> {
    let crate::config::unit::UnitSpec::Service(unit) = &config.spec else {
        return Err("Only service units are supported right now".to_string());
    };
    let program = build_seccomp(unit.seccomp.as_ref())?;
    ctx.logger
        .lock()
        .await
        .info(&format!("Created seccomp program: {:?}", program));
    let cgroup_fd =
        build_cgroup(&ctx, &config.name, unit.cgroup.as_ref()).await?;
    let clone_pipes = pipes::Pipes::new()?;
    let child_args = child::ChildArgs {
        pipes: clone_pipes.clone(),
        exec: (&unit.exec).try_into().map_err(|e| {
            format!("Failed to convert exec config to child exec args: {e}")
        })?,
    };
    let pid_n = clone3(unit, cgroup_fd)?;
    if pid_n == 0 {
        child::main(child_args)
    }
    drop(child_args);
    let pidfd = unsafe {
        <std::os::fd::OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(pid_n)
    };
    let mut parent_ends = clone_pipes.into_parent_ends()?;

    let mut b = [0u8; 1];
    if tokio::io::AsyncReadExt::read(&mut parent_ends.ready_reader, &mut b)
        .await
        .map_err(|e| e.to_string())?
        == 0
    {
        return Err(format!("{}: child died before ready", config.name));
    }
    tokio::io::AsyncWriteExt::write_all(&mut parent_ends.go_writer, &[1])
        .await
        .map_err(|e| e.to_string())?;

    let mut e = Vec::new();
    tokio::io::AsyncReadExt::read_to_end(&mut parent_ends.err_reader, &mut e)
        .await
        .map_err(|e| e.to_string())?;
    match e.len() {
        0 => ctx
            .logger
            .lock()
            .await
            .info(&format!("{}: started pid {pid_n}", config.name)),
        4 => {
            return Err(format!(
                "{}: child setup/exec failed: {}",
                config.name,
                std::io::Error::from_raw_os_error(i32::from_ne_bytes(
                    e[..4].try_into().unwrap()
                ))
            ));
        }
        n => return Err(format!("{}: bad err pipe length {n}", config.name)),
    };
    let mut lines = tokio::io::AsyncBufReadExt::lines(
        tokio::io::BufReader::new(parent_ends.logs_reader),
    );
    while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
        ctx.logger
            .lock()
            .await
            .info(&format!("[{}] {line}", config.name));
    }
    ctx.logger
        .lock()
        .await
        .info(&format!("[{}] exited", config.name));
    Ok(())
}
