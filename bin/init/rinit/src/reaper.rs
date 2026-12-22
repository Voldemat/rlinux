pub struct PidSignal {
    pub pid: std::ffi::c_int,
    pub exit_status: std::ffi::c_int,
}

async fn wait_for_pid() -> Result<Option<PidSignal>, String> {
    let mut exit_status: std::ffi::c_int = 0;
    let status = unsafe {
        rinitlib::syscalls::syscall4(
            rinitlib::syscalls::Sysno::wait4,
            -1isize as usize,
            &mut exit_status as *mut _ as usize,
            rinitlib::linux_raw_sys::general::WNOHANG as usize,
            0,
        )
    };
    match status {
        Err(e) => {
            if e.into_raw() == rinitlib::linux_raw_sys::errno::ECHILD as i32 {
                Ok(None)
            } else {
                Err(format!("waitpid failed with error: {}", e.into_raw()))
            }
        }
        Ok(0) => Ok(None),
        Ok(pid) => Ok(Some(PidSignal {
            pid: pid as std::ffi::c_int,
            exit_status,
        })),
    }
}

pub async fn main(ctx: super::context::Context) -> Result<(), String> {
    let mut sigchld =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::child())
            .map_err(|e| e.to_string())?;
    loop {
        match wait_for_pid().await? {
            Some(PidSignal { pid, exit_status }) => ctx
                .logger
                .lock()
                .await
                .info(&format!("[reaper] Reaped pid: {pid}: {}", exit_status)),
            None => {
                if sigchld.recv().await.is_none() {
                    return Err("SIGCHLD stream closed".into());
                }
                continue;
            }
        }
    }
}
