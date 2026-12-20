use crate::actors::actor::cgroup::utils;

pub async fn configure(
    path: String,
    conf: &crate::config::shared::cgroup::pid::PidsLimits,
) -> std::io::Result<()> {
    utils::cg_write(path + ".max", conf.max.to_string()).await
}
