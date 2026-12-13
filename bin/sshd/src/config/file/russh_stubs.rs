#[derive(Debug, serde::Deserialize)]
pub enum MethodKind {
    None,
    Password,
    PublicKey,
    HostBased,
    KeyboardInteractive,
    GssapiWithMic,
}

impl From<MethodKind> for russh::MethodKind {
    fn from(value: MethodKind) -> Self {
        match value {
            MethodKind::None => Self::None,
            MethodKind::Password => Self::Password,
            MethodKind::PublicKey => Self::PublicKey,
            MethodKind::HostBased => Self::HostBased,
            MethodKind::KeyboardInteractive => Self::KeyboardInteractive,
            MethodKind::GssapiWithMic => Self::GssapiWithMic,
        }
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "lowercase")]
pub enum SshId {
    Standard(String),
    Raw(String),
}

impl From<SshId> for russh::SshId {
    fn from(value: SshId) -> Self {
        match value {
            SshId::Standard(s) => Self::Standard(std::borrow::Cow::Owned(s)),
            SshId::Raw(s) => Self::Raw(std::borrow::Cow::Owned(s)),
        }
    }
}

#[derive(serde::Deserialize)]
pub struct LimitsConfig {
    pub rekey_write_limit: usize,
    pub rekey_read_limit: usize,
    #[serde(with = "humantime_serde")]
    pub rekey_time_limit: std::time::Duration,
}

impl From<LimitsConfig> for russh::Limits {
    fn from(value: LimitsConfig) -> Self {
        Self {
            rekey_write_limit: value.rekey_write_limit,
            rekey_read_limit: value.rekey_read_limit,
            rekey_time_limit: value.rekey_time_limit,
        }
    }
}

macro_rules! russh_name {
    ($wrapper:ident, $inner:ty, $what:literal) => {
        #[derive(Debug, Clone, Copy, serde::Deserialize)]
        #[serde(try_from = "String")]
        pub struct $wrapper($inner);

        impl TryFrom<String> for $wrapper {
            type Error = String;
            fn try_from(s: String) -> Result<Self, String> {
                <$inner>::try_from(s.as_str())
                    .map($wrapper)
                    .map_err(|_| format!("unsupported {}: {s}", $what))
            }
        }

        impl From<$wrapper> for $inner {
            fn from(v: $wrapper) -> Self {
                v.0
            }
        }
    };
}

russh_name!(KexName, russh::kex::Name, "kex algorithm");
russh_name!(CipherName, russh::cipher::Name, "cipher");
russh_name!(MacName, russh::mac::Name, "mac");
russh_name!(CompressionName, russh::compression::Name, "compression");

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(try_from = "String")]
pub struct KeyAlgorithm(russh::keys::Algorithm);

impl TryFrom<String> for KeyAlgorithm {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
            .map_err(|e| format!("invalid key algorithm {s:?}: {e}"))
            .map(Self)
    }
}

impl From<KeyAlgorithm> for russh::keys::Algorithm {
    fn from(v: KeyAlgorithm) -> Self {
        v.0
    }
}

#[derive(serde::Deserialize)]
pub struct PreferedConfig {
    pub kex: Vec<KexName>,
    pub key_algorithms: Vec<KeyAlgorithm>,
    pub cipher: Vec<CipherName>,
    pub mac: Vec<MacName>,
    pub compression: Vec<CompressionName>,
}

impl From<PreferedConfig> for russh::Preferred {
    fn from(v: PreferedConfig) -> Self {
        fn conv<T: Into<U>, U: Clone>(
            v: Vec<T>,
        ) -> std::borrow::Cow<'static, [U]> {
            std::borrow::Cow::Owned(v.into_iter().map(Into::into).collect())
        }
        Self {
            kex: conv(v.kex),
            key: conv(v.key_algorithms),
            host_key_certificates: std::borrow::Cow::Borrowed(&[]),
            cipher: conv(v.cipher),
            mac: conv(v.mac),
            compression: conv(v.compression),
        }
    }
}
