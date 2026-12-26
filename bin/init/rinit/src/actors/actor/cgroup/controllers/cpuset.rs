use crate::actors::actor::cgroup::utils;

pub async fn configure(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    path: String,
    conf: &crate::config::shared::cgroup::cpuset::CpusetLimits,
) -> std::io::Result<()> {
    let (_, results) = unsafe {
        async_scoped::TokioScope::scope_and_collect(|scope| {
            if let Some(cpus) = &conf.cpus {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".cpus",
                    cpus.to_string(),
                ));
            }
            if let Some(mems) = &conf.mems {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".mems",
                    mems.to_string(),
                ));
            }
            if let Some(cpu_exclusive) = &conf.cpus_exclusive {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".cpus.exclusive",
                    cpu_exclusive.to_string(),
                ));
            }
        })
        .await
    };
    results
        .into_iter()
        .flatten()
        .collect::<std::io::Result<()>>()?;
    if let Some(partition) = &conf.partition {
        let file_path = path.clone() + ".cpus.partition";
        utils::cg_write(cgroup_fs_fd, &file_path, partition.to_string())
            .await?;
        let partition_factual =
            utils::cg_read(cgroup_fs_fd, &file_path).await?;
        if partition_factual.contains("invalid") {
            return Err(std::io::Error::other(format!(
                "{file_path}: {partition_factual}",
            )));
        }
    }
    Ok(())
}
