use std::{fmt, marker::PhantomData};

pub fn false_or_map<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: serde::de::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    struct V<T>(PhantomData<T>);

    impl<'de, T: serde::Deserialize<'de>> serde::de::Visitor<'de> for V<T> {
        type Value = Option<T>;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("`false` or a map")
        }

        fn visit_bool<E: serde::de::Error>(
            self,
            b: bool,
        ) -> Result<Self::Value, E> {
            if b {
                Err(E::invalid_value(serde::de::Unexpected::Bool(true), &self))
            } else {
                Ok(None)
            }
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            map: A,
        ) -> Result<Self::Value, A::Error> {
            T::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                .map(Some)
        }

        // optional: also accept `key:` (null) / missing as None
        fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
    }

    d.deserialize_any(V(PhantomData))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[allow(non_camel_case_types)]
#[repr(u64)]
pub enum MountFlag {
    MS_RDONLY = 1 << 0,
    MS_NOSUID = 1 << 1,
    MS_NODEV = 1 << 2,
    MS_NOEXEC = 1 << 3,
    MS_SYNCHRONOUS = 1 << 4,
    MS_REMOUNT = 1 << 5,
    MS_MANDLOCK = 1 << 6,
    MS_DIRSYNC = 1 << 7,
    MS_NOSYMFOLLOW = 1 << 8,
    MS_NOATIME = 1 << 10,
    MS_NODIRATIME = 1 << 11,
    MS_BIND = 1 << 12,
    MS_MOVE = 1 << 13,
    MS_REC = 1 << 14,
    MS_SILENT = 1 << 15,
    MS_UNBINDABLE = 1 << 17,
    MS_PRIVATE = 1 << 18,
    MS_SLAVE = 1 << 19,
    MS_SHARED = 1 << 20,
    MS_RELATIME = 1 << 21,
    MS_STRICTATIME = 1 << 24,
    MS_LAZYTIME = 1 << 25,
}

#[derive(Debug, serde::Deserialize)]
pub struct MountSpec {
    pub source: String,
    pub target: std::path::PathBuf,
    pub fstype: String,
    pub mountflags: Vec<MountFlag>,
    pub data: Option<String>
}

#[derive(Debug, serde::Deserialize)]
pub struct MountNamespace {
    pub mounts: Vec<MountSpec>,
}

pub enum VethEndAddr {
    CIDR(cidr::IpCidr),
}

pub struct VethEndConf {
    pub addr: cidr::IpCidr
}

#[derive(Debug, serde::Deserialize)]
pub struct VethInterfaceSpec {
    pub host: VethInterfaceHostSpec
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", content = "spec", rename_all = "lowercase")]
pub enum InterfaceSpec {
    Veth(VethInterfaceSpec)
}

#[derive(Debug, serde::Deserialize)]
pub struct Interface {
    pub name: String,
    #[serde(flatten)]
    pub spec: InterfaceSpec
}

#[derive(Debug, serde::Deserialize)]
pub struct NetNamespace {
    pub interfaces: Vec<Interface>
}

#[derive(Debug, serde::Deserialize)]
pub struct Namespaces {
    #[serde(deserialize_with = "false_or_map")]
    pub mount: Option<MountNamespace>,
    #[serde(deserialize_with = "false_or_map")]
    pub net: Option<NetNamespace>,
}

#[derive(Debug, serde::Deserialize)]
pub struct Service {
    pub chroot: std::path::PathBuf,
    pub namespaces: Namespaces,
}

#[derive(Debug, serde::Deserialize)]
pub struct Script {}

#[derive(Debug, serde::Deserialize)]
pub struct FilesystemRestartConditions {
    pub on_change: Vec<std::path::PathBuf>,
}

#[derive(Debug, serde::Deserialize)]
pub struct RestartConditions {
    pub filesystem: FilesystemRestartConditions,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "kind", content = "spec", rename_all = "lowercase")]
pub enum UnitSpec {
    Service(Service),
    Script(Script),
}

#[derive(Debug, serde::Deserialize)]
pub struct Unit {
    pub name: String,
    pub restart_conditions: RestartConditions,
    #[serde(flatten)]
    pub spec: UnitSpec,
}

fn init(logger: &mut rinitlib::logger::KernelLogger) -> Result<(), String> {
    Ok(())
}

fn main() {
    let mut logger = match rinitlib::logger::KernelLogger::new("rinit") {
        Ok(l) => l,
        Err(_) => {
            return;
        }
    };
    if let Err(e) = init(&mut logger) {
        logger.error(&e);
    };
    rinitlib::loop_forever();
}
