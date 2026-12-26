use crate::actors::actor::cgroup::utils;

pub async fn configure(
    cgroup_fs_fd: std::os::fd::BorrowedFd<'_>,
    path: String,
    conf: &crate::config::shared::cgroup::cpu::CpuLimits,
) -> std::io::Result<()> {
    let (_, results) = unsafe {
        async_scoped::TokioScope::scope_and_collect(|scope| {
            if let Some(weight) = conf.weight {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".weight",
                    weight.to_string(),
                ));
            };
            if let Some(max) = &conf.max {
                scope.spawn(utils::cg_write(
                    cgroup_fs_fd,
                    path.clone() + ".max",
                    format!(
                        "{} {}",
                        max.quota.as_micros(),
                        max.period.as_micros()
                    ),
                ));
                if let Some(burst) = max.burst {
                    scope.spawn(utils::cg_write(
                        cgroup_fs_fd,
                        path.clone() + ".max.burst",
                        burst.as_micros().to_string(),
                    ));
                }
            };
            if let Some(uclamp) = &conf.uclamp {
                if let Some(min) = uclamp.min {
                    scope.spawn(utils::cg_write(
                        cgroup_fs_fd,
                        path.clone() + ".uclamp.min",
                        format!("{min:.2}"),
                    ))
                }
                if let Some(max) = uclamp.max {
                    scope.spawn(utils::cg_write(
                        cgroup_fs_fd,
                        path.clone() + ".uclamp.max",
                        format!("{max:.2}"),
                    ))
                }
            }
            scope.spawn(utils::cg_write(
                cgroup_fs_fd,
                path + ".idle",
                if conf.idle { b"1" } else { b"0" },
            ));
        })
        .await
    };
    results
        .into_iter()
        .flatten()
        .collect::<std::io::Result<()>>()
}
