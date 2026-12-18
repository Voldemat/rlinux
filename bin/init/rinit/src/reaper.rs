use rinitlib::libc;

async fn wait_for_pid() -> Result<Option<std::ffi::c_int>, String> {
    let status = unsafe {
        rinitlib::libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG)
    };
    match status {
        -1 => {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::ECHILD) {
                Ok(None)
            } else {
                Err(format!("waitpid failed with error: {error}"))
            }
        }
        0 => Ok(None),
        pid => Ok(Some(pid)),
    }
}

pub async fn main(ctx: super::context::Context) -> Result<(), String> {
    let mut sigchld =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::child())
            .map_err(|e| e.to_string())?;
    loop {
        match wait_for_pid().await? {
            Some(pid) => ctx
                .logger
                .lock()
                .await
                .info(&format!("[reaper] Reaped pid: {pid}")),
            None => {
                if sigchld.recv().await.is_none() {
                    return Err("SIGCHLD stream closed".into());
                }
                continue;
            }
        }
    }
}
