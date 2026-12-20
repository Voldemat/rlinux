use crate::actors::actor::cgroup::utils;

pub async fn configure(
    cgroup_cpu_path: String,
    conf: &crate::config::shared::cgroup::cpu::CpuLimits,
) -> std::io::Result<()> {
    let mut group = tokio::task::JoinSet::<std::io::Result<()>>::new();
    if let Some(weight) = conf.weight {
        group.spawn(utils::cg_write(
            cgroup_cpu_path.clone() + ".weight",
            weight.to_string(),
        ));
    };
    if let Some(max) = &conf.max {
        group.spawn(utils::cg_write(
            cgroup_cpu_path.clone() + ".max",
            format!("{} {}", max.quota.as_micros(), max.period.as_micros()),
        ));
        if let Some(burst) = max.burst {
            group.spawn(utils::cg_write(
                cgroup_cpu_path.clone() + ".max.burst",
                burst.as_micros().to_string(),
            ));
        }
    };
    group.spawn(utils::cg_write(
        cgroup_cpu_path + ".idle",
        if conf.idle { b"1" } else { b"0" },
    ));
    group.join_all().await.into_iter().collect()
}
