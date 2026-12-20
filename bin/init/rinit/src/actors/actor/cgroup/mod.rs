pub mod controllers;
pub mod utils;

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
    let subtree_control = utils::build_subtree_control_string(conf);
    utils::cg_write("/mnt/cgroup.subtree_control", &subtree_control).await?;

    let cgroup_path = std::path::PathBuf::from(format!(
        "/mnt/{}",
        service_name.replace(".", "/")
    ));
    tokio::fs::create_dir_all(&cgroup_path).await?;
    controllers::configure(conf, &cgroup_path).await?;
    Ok(cgroup_path)
}
