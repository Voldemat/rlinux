mod config;
mod context;
mod reaper;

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
    let units = std::fs::read_dir(&conf.unit_file_dir)
        .map_err(|e| {
            format!(
                "Failed to read unit_file_dir {}: {}",
                conf.unit_file_dir.display(),
                e
            )
        })?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to read dir entry: {}", e))?
        .into_iter()
        .map(|entry| {
            std::fs::OpenOptions::new()
                .read(true)
                .open(entry.path())
                .map_err(|e| {
                    format!("Failed to read {}: {}", entry.path().display(), e)
                })
                .and_then(|reader| {
                    yaml_serde::from_reader::<_, config::unit::Unit>(reader)
                        .map_err(|e| {
                            format!(
                                "Failed to parse yaml from {}: {}",
                                entry.path().display(),
                                e
                            )
                        })
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    logger.lock().await.info(&format!("{:?}", units));
    let ctx = context::Context {
        config: std::sync::Arc::new(conf),
        logger: logger.clone(),
    };
    let mut group = tokio::task::JoinSet::<Result<(), String>>::new();
    group.spawn(reaper::main(ctx.clone()));
    for (index, e) in group
        .join_all()
        .await
        .into_iter()
        .enumerate()
        .filter_map(|(index, v)| v.err().map(|e| (index, e)))
    {
        logger
            .lock()
            .await
            .error(&format!("Task {index} failed with error: {e}"))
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
