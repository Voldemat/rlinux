async fn load_seccomp(
    ctx: &crate::context::Context,
    filter_path: Option<&std::path::PathBuf>,
) -> Result<Option<seccomp::seccompiler::BpfProgram>, String> {
    let r = filter_path
        .map(|path| {
            std::fs::read(path)
                .map_err(|e| {
                    format!("Failed to read filter {}: {}", path.display(), e)
                })
                .map(|seccomp| seccomp::decompile(&seccomp))
        })
        .transpose()?;
    if r.is_some() {
        ctx.logger.lock().await.info("Loaded seccomp program");
    }
    Ok(r)
}

async fn build_cgroup(
    ctx: &crate::context::Context,
    unit_name: &std::ffi::CStr,
    conf: Option<&crate::config::shared::cgroup::Cgroup>,
) -> Result<Option<std::os::fd::OwnedFd>, String> {
    let result =
        futures::future::OptionFuture::from(conf.map(async |cgroup| {
            super::cgroup::create_cgroup(
                std::os::fd::AsFd::as_fd(&ctx.cgroup_fs_fd.as_ref()),
                unit_name,
                cgroup,
            )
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

pub struct Spec {
    pub seccomp: Option<seccomp::seccompiler::BpfProgram>,
    pub cgroup_fd: Option<std::os::fd::OwnedFd>,
    pub exec_args: super::child::ExecArgs,
    pub pipes: super::pipes::Pipes,
    pub devnull_read_fd: std::os::fd::OwnedFd,
}

pub async fn create_spec(
    ctx: &crate::context::Context,
    unit: &crate::config::unit::Unit,
) -> Result<Spec, String> {
    return Ok(Spec {
        seccomp: load_seccomp(ctx, unit.spec.seccomp.as_ref()).await?,
        cgroup_fd: build_cgroup(ctx, &unit.name, unit.spec.cgroup.as_ref())
            .await?,
        pipes: super::pipes::Pipes::new()?,
        devnull_read_fd: tokio::fs::OpenOptions::new()
            .read(true)
            .open("/sdev/null")
            .await
            .map_err(|e| format!("Failed to open /dev/null for read: {e}"))?
            .into_std()
            .await
            .into(),
        exec_args: (&unit.spec.exec).try_into().map_err(|e| {
            format!("Failed to convert exec config to child exec args: {e}")
        })?,
    });
}
