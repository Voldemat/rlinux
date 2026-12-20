pub async fn configure_cpu_controller(
    cgroup_cpu_path: String,
    conf: &crate::config::shared::cgroup::cpu::CpuLimits,
) -> std::io::Result<()> {
    let mut group = tokio::task::JoinSet::<std::io::Result<()>>::new();
    if let Some(weight) = conf.weight {
        group.spawn(cg_write(
            cgroup_cpu_path.clone() + ".weight",
            weight.to_string(),
        ));
    };
    if let Some(max) = &conf.max {
        group.spawn(cg_write(
            cgroup_cpu_path.clone() + ".max",
            format!("{} {}", max.quota.as_micros(), max.period.as_micros()),
        ));
        if let Some(burst) = max.burst {
            group.spawn(cg_write(
                cgroup_cpu_path.clone() + ".max.burst",
                burst.as_micros().to_string(),
            ));
        }
    };
    group.spawn(cg_write(
        cgroup_cpu_path + ".idle",
        if conf.idle { b"1" } else { b"0" },
    ));
    group.join_all().await.into_iter().collect()
}

fn build_subtree_control_string(
    conf: &crate::config::shared::cgroup::Cgroup,
) -> String {
    let mut parts = Vec::<&str>::new();
    if conf.cpu.is_some() {
        parts.push("+cpu");
    };
    if conf.cpuset.is_some() {
        parts.push("+cpuset");
    };
    if conf.pids.is_some() {
        parts.push("+pids");
    };
    if conf.memory.is_some() {
        parts.push("+memory");
    };
    if conf.io.is_some() {
        parts.push("+io");
    };
    parts.join(" ")
}

async fn cg_write(
    path: impl AsRef<std::path::Path>,
    value: impl AsRef<[u8]>,
) -> std::io::Result<()> {
    let mut f = tokio::fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .await
        .map_err(|e| {
            std::io::Error::new(
                e.kind(),
                format!("Failed to open file {}: {e}", path.as_ref().display()),
            )
        })?;
    tokio::io::AsyncWriteExt::write_all(&mut f, value.as_ref()).await
}

pub async fn create_cgroup(
    service_name: &str,
    conf: &crate::config::shared::cgroup::Cgroup,
) -> Result<std::path::PathBuf, std::io::Error> {
    tokio::task::spawn_blocking(|| {
        rinitlib::mount_virtual_filesystem(c"/mnt", c"cgroup2")
    })
    .await??;
    tokio::fs::set_permissions(
        "/mnt",
        <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(
            0o755,
        ),
    )
    .await?;
    let subtree_control = build_subtree_control_string(conf);
    cg_write("/mnt/cgroup.subtree_control", &subtree_control).await?;

    let cgroup_path = std::path::PathBuf::from(format!(
        "/mnt/{}",
        service_name.replace(".", "/")
    ));
    tokio::fs::create_dir_all(&cgroup_path).await?;
    let (_, results) = unsafe {
        async_scoped::TokioScope::scope_and_collect(|scope| {
            if let Some(cpu) = &conf.cpu {
                scope.spawn(configure_cpu_controller(
                    cgroup_path.join("cpu").to_string_lossy().to_string(),
                    cpu,
                ));
            };
        })
        .await
    };
    results
        .into_iter()
        .flatten()
        .collect::<std::io::Result<()>>()?;
    Ok(cgroup_path)
}
