pub fn build_subtree_control_string(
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

pub async fn cg_write(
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

