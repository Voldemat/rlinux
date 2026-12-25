mod actors;
mod config;
mod context;
mod reaper;
mod shared;

async fn init(
    logger: std::sync::Arc<tokio::sync::Mutex<rinitlib::logger::KernelLogger>>,
) -> Result<(), String> {
    let conf: config::Config = std::fs::OpenOptions::new()
        .read(true)
        .open("/rinit.yaml")
        .map_err(|e| format!("Failed to read /rinit.yaml: {}", e))
        .and_then(|reader| {
            yaml_serde::from_reader(reader).map_err(|e| {
                format!("Failed to parse yaml from /rinit.yaml: {}", e)
            })
        })?;
    logger.lock().await.info("Loaded /rinit.yaml config");
    let cgroup_fs_fd: std::sync::Arc<std::os::fd::OwnedFd> =
        rinitlib::mount_virtual_filesystem(c"cgroup2")
            .map(Into::into)
            .map_err(|e| format!("Failed to open cgroup2 fs fd: {e}"))?;
    rinitlib::fchmodat(std::os::fd::AsFd::as_fd(&cgroup_fs_fd), c".", 0o755)
        .map_err(|e| {
            format!("Failed to change permissons of cgroup2 fs: {e}")
        })?;
    let ctx = context::Context {
        config: std::sync::Arc::new(conf),
        logger: logger.clone(),
        cgroup_fs_fd,
        proc_fs_fd: rinitlib::mount_virtual_filesystem(c"proc")
            .map(Into::into)
            .map_err(|e| format!("Failed top open proc fs fd: {e}"))?,
    };
    let mut group = tokio::task::JoinSet::<Result<(), String>>::new();
    group.spawn(reaper::main(ctx.clone()));
    group.spawn(actors::main(ctx.clone()));
    while let Some(join_result) = group.join_next().await {
        match join_result {
            Ok(task_result) => match task_result {
                Ok(()) => {}
                Err(task_error) => logger
                    .lock()
                    .await
                    .error(&format!("Task failed with error: {task_error}")),
            },
            Err(join_error) => logger
                .lock()
                .await
                .error(&format!("Task failed with error: {join_error}")),
        }
    }
    Ok(())
}

fn main() {
    let logger = match rinitlib::logger::KernelLogger::new("rinit") {
        Ok(l) => std::sync::Arc::new(tokio::sync::Mutex::new(l)),
        Err(e) => {
            std::process::exit(e.raw_os_error().unwrap_or(255));
        }
    };
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            if let Ok(mut l) = logger.try_lock() {
                l.error(&format!("Failed to build tokio runtime: {e}"));
            }
            rinitlib::loop_forever()
        }
    };
    if let Err(e) = rt.block_on(init(logger.clone()))
        && let Ok(mut l) = logger.try_lock()
    {
        l.error(&format!("init exited: {}", e))
    };
    rinitlib::loop_forever();
}
