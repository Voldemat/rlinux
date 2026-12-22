mod config;
mod server;

#[cfg(target_os = "linux")]
fn landlock_init() -> Result<(), landlock::RulesetError> {
    use landlock::Compatible;
    use landlock::RulesetAttr;
    use landlock::RestrictSelfAttr;
    let abi = landlock::ABI::V10;
    let status = landlock::Ruleset::default()
        .set_compatibility(landlock::CompatLevel::HardRequirement)
        .handle_access(<landlock::AccessFs as landlock::Access>::from_all(abi))?
        .handle_access(<landlock::AccessNet as landlock::Access>::from_all(abi))?
        .scope(<landlock::Scope as landlock::Access>::from_all(abi))?
        .create()?
        .all_threads(true)?
        .restrict_self()?;
    assert_eq!(status.ruleset, landlock::RulesetStatus::FullyEnforced);
    Ok(())
}

#[tokio::main]
async fn main() {
    let path_to_config = std::env::args()
        .nth(1)
        .expect("Expected path to config file as first argument");
    let file_config: config::file::Config = yaml_serde::from_reader(
        std::fs::OpenOptions::new()
            .read(true)
            .open(path_to_config)
            .unwrap(),
    )
    .unwrap();
    let listeners = futures::future::join_all(
        file_config
            .bind_addresses
            .iter()
            .map(async |addr| {
                tokio::net::TcpListener::bind(addr).await.unwrap()
            })
            .collect::<Vec<_>>(),
    )
    .await;
    let runtime_config = std::sync::Arc::new(file_config.try_into().unwrap());
    #[cfg(target_os = "linux")]
    landlock_init().unwrap();
    server::Server::new(runtime_config).serve(listeners).await;
}
