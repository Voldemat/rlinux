mod config;

fn init(logger: &mut rinitlib::logger::KernelLogger) -> Result<(), String> {
    let conf: config::Config = std::fs::OpenOptions::new()
        .read(true)
        .open("/rinit.yaml")
        .map_err(|e| format!("Failed to read /rinit.yaml: {}", e))
        .and_then(|reader| {
            yaml_serde::from_reader(reader).map_err(|e| {
                format!("Failed to parse yaml from /rinit.yaml: {}", e)
            })
        })?;
    logger.info("Loaded /rinit.yaml config");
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
    logger.info(&format!("{:?}", units));
    Ok(())
}

fn main() {
    let mut logger = match rinitlib::logger::KernelLogger::new("rinit") {
        Ok(l) => l,
        Err(e) => {
            std::process::exit(e.raw_os_error().unwrap_or(255));
        }
    };
    if let Err(e) = init(&mut logger) {
        logger.error(&e);
    };
    rinitlib::loop_forever();
}
