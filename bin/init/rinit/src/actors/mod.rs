pub mod actor;

pub async fn main(ctx: crate::context::Context) -> Result<(), String> {
    ctx.logger.lock().await.info("Actors task started");
    let units = std::fs::read_dir(&ctx.config.unit_file_dir)
        .map_err(|e| {
            format!(
                "Failed to read unit_file_dir {}: {}",
                ctx.config.unit_file_dir.display(),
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
                    yaml_serde::from_reader::<_, crate::config::unit::Unit>(
                        reader,
                    )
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
    ctx.logger.lock().await.info(&format!("{:?}", units));

    let mut group = tokio::task::JoinSet::<Result<(), String>>::new();
    for unit in units {
        group.spawn(actor::Actor::new(ctx.clone(), unit).main());
    }
    for e in group.join_all().await.into_iter().filter_map(|r| r.err()) {
        ctx.logger
            .lock()
            .await
            .error(&format!("Task failed with error: {e}"))
    }
    Ok(())
}
