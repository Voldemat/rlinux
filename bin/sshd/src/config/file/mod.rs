pub mod russh_stubs;

#[derive(serde::Deserialize)]
pub struct SSHConfig {
    pub server_id: russh_stubs::SshId,
    pub methods: Vec<russh_stubs::MethodKind>,
    #[serde(with = "humantime_serde")]
    pub auth_rejection_timeout: std::time::Duration,
    #[serde(with = "humantime_serde")]
    pub auth_rejection_time_initial: std::time::Duration,
    pub host_key_paths: Vec<std::path::PathBuf>,
    pub host_certificate_paths: Vec<std::path::PathBuf>,
    pub limits: russh_stubs::LimitsConfig,
    pub window_size: u32,
    pub maximum_packet_size: u16,
    pub channel_buffer_size: usize,
    pub event_buffer_size: usize,
    pub prefered: russh_stubs::PreferedConfig,
    pub max_auth_attempts: usize,
    #[serde(with = "humantime_serde")]
    pub inactivity_timeout: std::time::Duration,
    #[serde(with = "humantime_serde")]
    pub keepalive_interval: Option<std::time::Duration>,
    pub keepalive_max: usize,
    pub nodelay: bool,
}

#[derive(serde::Deserialize)]
pub struct UserConfig {
    pub username: String,
    pub otp_secret_path: std::path::PathBuf,
    pub key_paths: Vec<std::path::PathBuf>,
}

#[derive(serde::Deserialize)]
pub struct Config {
    pub ssh: SSHConfig,
    pub otp: super::shared::OTPConfig,
    pub users: Vec<UserConfig>,
    pub bind_addresses: Vec<std::net::SocketAddr>,
}
