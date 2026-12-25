use crate::actors::actor::cgroup::utils;

pub async fn configure(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    path: String,
    conf: &crate::config::shared::cgroup::memory::MemoryLimits,
) -> std::io::Result<()> {
    let (_, results) = unsafe {
        async_scoped::TokioScope::scope_and_collect(|scope| {
            if let Some(high) = conf.high {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".high",
                    high.to_string(),
                    false,
                ));
            };
            if let Some(low) = conf.low {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".low",
                    low.to_string(),
                    false,
                ));
            };
            if let Some(min) = conf.min {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".min",
                    min.to_string(),
                    false,
                ));
            };
            if let Some(max) = conf.max {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".max",
                    max.to_string(),
                    false,
                ));
            };
            if let Some(swap_high) = conf.swap_high {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".swap.high",
                    swap_high.to_string(),
                    false,
                ));
            };
            if let Some(swap_max) = conf.swap_max {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".swap.max",
                    swap_max.to_string(),
                    false,
                ));
            };
            if let Some(zswap_max) = conf.zswap_max {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".zswap.max",
                    zswap_max.to_string(),
                    false,
                ));
            };
            if let Some(zswap_writeback) = conf.zswap_writeback {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".zswap.writeback",
                    if zswap_writeback { b"1" } else { b"0" },
                    false,
                ));
            }
            scope.spawn(utils::cg_write(
                cgroup_fs_fd,
                path.clone() + ".oom.group",
                if conf.oom_group { b"1" } else { b"0" },
                false,
            ));
        })
        .await
    };
    results
        .into_iter()
        .flatten()
        .collect::<std::io::Result<()>>()
}
