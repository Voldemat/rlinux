use crate::actors::actor::cgroup::utils;

pub async fn configure(
    path: String,
    conf: &crate::config::shared::cgroup::memory::MemoryLimits,
) -> std::io::Result<()> {
    let mut group = tokio::task::JoinSet::<std::io::Result<()>>::new();
    if let Some(high) = conf.high {
        group.spawn(utils::cg_write(path.clone() + ".high", high.to_string()));
    };
    if let Some(low) = conf.low {
        group.spawn(utils::cg_write(path.clone() + ".low", low.to_string()));
    };
    if let Some(min) = conf.min {
        group.spawn(utils::cg_write(path.clone() + ".min", min.to_string()));
    };
    if let Some(max) = conf.max {
        group.spawn(utils::cg_write(path.clone() + ".max", max.to_string()));
    };
    if let Some(swap_high) = conf.swap_high {
        group.spawn(utils::cg_write(
            path.clone() + ".swap.high",
            swap_high.to_string(),
        ));
    };
    if let Some(swap_max) = conf.swap_max {
        group.spawn(utils::cg_write(
            path.clone() + ".swap.max",
            swap_max.to_string(),
        ));
    };
    if let Some(zswap_max) = conf.zswap_max {
        group.spawn(utils::cg_write(
            path.clone() + ".zswap.max",
            zswap_max.to_string(),
        ));
    };
    if let Some(zswap_writeback) = conf.zswap_writeback {
        group.spawn(utils::cg_write(
            path.clone() + ".zswap.writeback",
            if zswap_writeback { b"1" } else { b"0" },
        ));
    }
    group.spawn(utils::cg_write(
        path.clone() + ".oom.group",
        if conf.oom_group { b"1" } else { b"0" },
    ));
    group.join_all().await.into_iter().collect()
}
