pub mod user_registry;

pub struct Config {
    pub ssh: std::sync::Arc<russh::server::Config>,
    pub user_registry: user_registry::UserRegistry,
    pub otp_config: super::shared::OTPConfig,
}

impl TryFrom<super::file::SSHConfig> for russh::server::Config {
    type Error = String;

    fn try_from(value: super::file::SSHConfig) -> Result<Self, Self::Error> {
        let keys = value
            .host_key_paths
            .iter()
            .map(|path| {
                russh::keys::load_secret_key(path, None).map_err(|e| {
                    format!("failed to load host key {}: {e}", path.display())
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        let certificates = value
            .host_certificate_paths
            .iter()
            .map(|path| {
                russh::keys::load_openssh_certificate(path).map_err(|e| {
                    format!(
                        "failed to load host certificate {}: {e}",
                        path.display()
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        let methods: Vec<russh::MethodKind> =
            value.methods.into_iter().map(Into::into).collect();

        Ok(Self {
            server_id: value.server_id.into(),
            methods: russh::MethodSet::from(methods.as_slice()),
            auth_rejection_time: value.auth_rejection_timeout,
            auth_rejection_time_initial: Some(
                value.auth_rejection_time_initial,
            ),
            keys,
            certificates,
            limits: value.limits.into(),
            window_size: value.window_size,
            maximum_packet_size: value.maximum_packet_size as u32,
            channel_buffer_size: value.channel_buffer_size,
            event_buffer_size: value.event_buffer_size,
            preferred: value.prefered.into(),
            max_auth_attempts: value.max_auth_attempts,
            inactivity_timeout: Some(value.inactivity_timeout),
            keepalive_interval: value.keepalive_interval,
            keepalive_max: value.keepalive_max,
            nodelay: value.nodelay,
        })
    }
}

impl TryFrom<super::file::Config> for Config {
    type Error = String;

    fn try_from(value: super::file::Config) -> Result<Self, Self::Error> {
        let user_registry = user_registry::UserRegistry::new(
            value
                .users
                .into_iter()
                .map(|user| user.try_into())
                .collect::<Result<Vec<_>, _>>()?,
        );
        let ssh = value.ssh.try_into().unwrap();
        Ok(Self {
            ssh: std::sync::Arc::new(ssh),
            user_registry,
            otp_config: value.otp,
        })
    }
}
