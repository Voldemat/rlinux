use futures::{FutureExt, TryFutureExt};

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
    let cgroup_path =
        futures::future::OptionFuture::from(conf.map(async |cgroup| {
            cgroup::create_cgroup(unit_name, cgroup)
                .await
                .map_err(|e| e.to_string())
        }))
        .await
        .transpose()?;
    ctx.logger.lock().await.info(&format!(
        "Create cgroup: {:?}",
        cgroup_path.as_ref().map(|p| p.display())
    ));
    futures::future::OptionFuture::from(cgroup_path.map(async |cpath| {
        tokio::fs::OpenOptions::new()
            .read(true)
            .custom_flags(
                (rinitlib::linux_raw_sys::general::O_CLOEXEC
                    | rinitlib::linux_raw_sys::general::O_DIRECTORY)
                    as i32,
            )
            .open(cpath)
            .and_then(|file| file.into_std().map(|f| Ok(f.into())))
            .await
            .map_err(|e| format!("Failed to open cgroup path fd: {e}"))
    }))
    .await
    .transpose()
}

pub struct Pipes {
    pub ready_reader: tokio::net::unix::pipe::Receiver,
    pub ready_writer: std::os::fd::OwnedFd,
    pub go_reader: std::os::fd::OwnedFd,
    pub go_writer: tokio::net::unix::pipe::Sender,
    pub err_reader: tokio::net::unix::pipe::Receiver,
    pub err_writer: std::os::fd::OwnedFd,
    pub logs_reader: tokio::net::unix::pipe::Receiver,
    pub logs_writer: std::os::fd::OwnedFd,
}

fn build_pipes() -> Result<Pipes, String> {
    let (ready_reader, ready_writer) = pipes::create_read_pipe()
        .map_err(|e| format!("Failed to create ready read pipe: {e}"))?;
    let (go_reader, go_writer) = pipes::create_write_pipe()
        .map_err(|e| format!("Failed to create go write pipe: {e}"))?;
    let (err_reader, err_writer) = pipes::create_read_pipe()
        .map_err(|e| format!("Failed to create err read pipe: {e}"))?;
    let (logs_reader, logs_writer) = pipes::create_read_pipe()
        .map_err(|e| format!("Failed to create logs read pipe: {e}"))?;
    Ok(Pipes {
        ready_reader,
        ready_writer,
        go_reader,
        go_writer,
        err_reader,
        err_writer,
        logs_reader,
        logs_writer,
    })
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
    let pipes = build_pipes()?;
    let child_args = child::ChildArgs {
        pipes: child::ChildPipes {
            ready_writer: std::os::fd::AsRawFd::as_raw_fd(&pipes.ready_writer),
            ready_reader: std::os::fd::AsRawFd::as_raw_fd(&pipes.ready_reader),
            go_writer: std::os::fd::AsRawFd::as_raw_fd(&pipes.go_writer),
            go_reader: std::os::fd::AsRawFd::as_raw_fd(&pipes.go_reader),
            err_writer: std::os::fd::AsRawFd::as_raw_fd(&pipes.err_writer),
            err_reader: std::os::fd::AsRawFd::as_raw_fd(&pipes.err_reader),
            logs_writer: std::os::fd::AsRawFd::as_raw_fd(&pipes.logs_writer),
        },
        exec: (&unit.exec).try_into().map_err(|e| {
            format!("Failed to convert exec config to child exec args: {e}")
        })?,
    };
    let _signals_guard = signals::SignalsBlockGuard::new()
        .map_err(|e| format!("Failed to block signals: {e}"))?;
    let mut pidfd: std::ffi::c_int = -1;
    let clone_args = rinitlib::linux_raw_sys::general::clone_args {
        flags: build_clone3_flags(&unit.namespaces, cgroup_fd.is_some()),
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
        child::main(&child_args)
    }
    drop(_signals_guard); // restore mask BEFORE any .await
    drop(child_args);
    let pidfd = unsafe {
        <std::os::fd::OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(pidfd)
    };
    let Pipes {
        mut ready_reader,
        ready_writer,
        go_reader,
        mut go_writer,
        mut err_reader,
        err_writer,
        mut logs_reader,
        logs_writer,
    } = pipes;
    drop((ready_writer, go_reader, err_writer, logs_writer));

    let mut b = [0u8; 1];
    if tokio::io::AsyncReadExt::read(&mut ready_reader, &mut b)
        .await
        .map_err(|e| e.to_string())?
        == 0
    {
        return Err(format!("{}: child died before ready", config.name));
    }
    tokio::io::AsyncWriteExt::write_all(&mut go_writer, &[1])
        .await
        .map_err(|e| e.to_string())?;
    drop(go_writer);

    let mut e = Vec::new();
    tokio::io::AsyncReadExt::read_to_end(&mut err_reader, &mut e)
        .await
        .map_err(|e| e.to_string())?;
    match e.len() {
        0 => ctx
            .logger
            .lock()
            .await
            .info(&format!("{}: started pid {pid}", config.name)),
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
        tokio::io::BufReader::new(logs_reader),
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
