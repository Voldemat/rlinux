pub struct Actor {
    context: super::context::Context,
    config: crate::config::unit::Unit,
}

impl Actor {
    pub fn new(
        context: super::context::Context,
        unit: crate::config::unit::Unit,
    ) -> Self {
        Self {
            context,
            config: unit,
        }
    }

    pub async fn main(self) -> Result<(), String> {
        let crate::config::unit::UnitSpec::Service(unit) = self.config.spec
        else {
            return Err(
                "Only service units are supported right now".to_string()
            );
        };
        let program = crate::seccomp::build_program(&unit.seccomp)
            .map_err(|e| format!("Failed to build seccomp program: {e}"))?;
        self.context
            .logger
            .lock()
            .await
            .info(&format!("Created seccomp program: {:?}", program));
        Ok(())
    }
}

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
        group.spawn(Actor::new(ctx.clone(), unit).main());
    }
    for e in group.join_all().await.into_iter().filter_map(|r| r.err()) {
        ctx.logger
            .lock()
            .await
            .error(&format!("Task failed with error: {e}"))
    }
    Ok(())
}
