#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum SeccompArch {
    #[serde(rename = "x86_64")]
    X86_64,
    #[serde(rename = "aarch64")]
    AARCH64,
    #[serde(rename = "risc64")]
    RISC64,
}

impl SeccompArch {
    pub const fn get_target_arch() -> Self {
        cfg_select! {
            target_arch = "x86_64" => Self::X86_64,
            target_arch = "aarch64" => Self::AARCH64,
            target_arch = "riscv64" => Self::RISC64,
            _ => compile_error!("Target arch is not supported"),
        }
    }
}

impl From<SeccompArch> for seccompiler::TargetArch {
    fn from(value: SeccompArch) -> Self {
        match value {
            SeccompArch::X86_64 => Self::x86_64,
            SeccompArch::AARCH64 => Self::aarch64,
            SeccompArch::RISC64 => Self::riscv64,
        }
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seccomp(std::collections::HashMap<SeccompArch, SeccompForArch>);

impl Seccomp {
    pub fn get_for_arch(&self, arch: SeccompArch) -> Option<&SeccompForArch> {
        self.0.get(&arch)
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeccompForArch {
    pub default_action: SeccompAction,
    pub rules_action: SeccompAction,
    pub rules: Vec<SeccompRule>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeccompAction {
    Allow,
    Log,
    Errno(crate::shared::errno::Errno),
    Trap,
    Trace(u32),
    KillThread,
    KillProcess,
}

impl From<SeccompAction> for seccompiler::SeccompAction {
    fn from(value: SeccompAction) -> Self {
        match value {
            SeccompAction::Allow => Self::Allow,
            SeccompAction::Log => Self::Log,
            SeccompAction::Errno(e) => Self::Errno(e as u32),
            SeccompAction::Trap => Self::Trap,
            SeccompAction::Trace(n) => Self::Trace(n),
            SeccompAction::KillThread => Self::KillThread,
            SeccompAction::KillProcess => Self::KillProcess,
        }
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeccompRule {
    pub action: SeccompAction,
    pub syscalls: Vec<String>,
    #[serde(default)]
    pub args: Vec<ArgCondition>, // all must match (AND); use several rules for OR
}

fn resolve(arch: &SeccompArch, name: &str) -> Result<u32, seccompiler::Error> {
    let nr = match arch {
        SeccompArch::AARCH64 => {
            <syscalls::aarch64::Sysno as std::str::FromStr>::from_str(name)
                .map(|s| s.id())
        }
        SeccompArch::X86_64 => {
            <syscalls::x86_64::Sysno as std::str::FromStr>::from_str(name)
                .map(|s| s.id())
        }
        SeccompArch::RISC64 => {
            <syscalls::riscv64::Sysno as std::str::FromStr>::from_str(name)
                .map(|s| s.id())
        }
    };
    nr.map(|n| n as u32).map_err(|_| {
        seccompiler::Error::Seccomp(std::io::Error::other(format!(
            "unknown syscall {name:?} for {arch:?}"
        )))
    })
}

impl SeccompRule {
    pub fn to_seccompiler_structs(
        self: &SeccompRule,
        target_arch: SeccompArch,
    ) -> Result<
        std::collections::HashMap<i64, Vec<seccompiler::SeccompRule>>,
        seccompiler::Error,
    > {
        self.syscalls
            .iter()
            .map(|syscall| {
                resolve(&target_arch, syscall)
                    .map(|s| s as i64)
                    .and_then(|s| {
                        if self.args.is_empty() {
                            Ok((s, None))
                        } else {
                            self.args
                                .iter()
                                .map(TryInto::<seccompiler::SeccompCondition>::try_into)
                                .collect::<Result<Vec<_>, _>>()
                                .and_then(seccompiler::SeccompRule::new)
                                .map_err(Into::into)
                                .map(|rule| (s, Some(rule)))
                        }
                    })
            })
            .collect::<Result<Vec<_>, _>>()
            .and_then(|rules| {
                rules.into_iter().try_fold(
                    std::collections::HashMap::<
                        i64,
                        Vec<seccompiler::SeccompRule>,
                    >::new(),
                    |mut map, (key, value)| {
                        match value {
                            Some(v) => match map.get_mut(&key) {
                                Some(entry) => if entry.is_empty() {
                                    return Err(seccompiler::Error::Seccomp(
                                        std::io::Error::other(format!("Cannot mix uncondnitional and conditional rules for syscall: {}", key))
                                    ));
                                } else {
                                    entry.push(v);
                                },
                                None => {map.insert(key, vec![v]);}
                            }
                            None => match map.get_mut(&key) {
                                Some(entry) => if !entry.is_empty() {
                                    return Err(seccompiler::Error::Seccomp(
                                        std::io::Error::other(format!("Cannot mix uncondnitional and conditional rules for syscall: {}", key))
                                    ));
                                },
                                None => {map.insert(key, Vec::new());}
                            }
                        }
                        Ok(map)
                    },
                )
            })
    }
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "lowercase")]
pub enum ArgLen {
    Dword,
    Qword,
}

impl From<ArgLen> for seccompiler::SeccompCmpArgLen {
    fn from(value: ArgLen) -> Self {
        match value {
            ArgLen::Dword => Self::Dword,
            ArgLen::Qword => Self::Qword,
        }
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgCondition {
    pub index: u8, // 0..=5
    pub len: ArgLen,
    pub op: ArgOp,
    pub value: u64,
}

impl TryFrom<&ArgCondition> for seccompiler::SeccompCondition {
    type Error = seccompiler::BackendError;
    fn try_from(
        value: &ArgCondition,
    ) -> Result<Self, seccompiler::BackendError> {
        seccompiler::SeccompCondition::new(
            value.index,
            value.len.into(),
            value.op.into(),
            value.value,
        )
    }
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArgOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    MaskedEq { mask: u64 },
}

impl From<ArgOp> for seccompiler::SeccompCmpOp {
    fn from(value: ArgOp) -> Self {
        match value {
            ArgOp::Eq => Self::Eq,
            ArgOp::Ne => Self::Ne,
            ArgOp::Lt => Self::Lt,
            ArgOp::Le => Self::Le,
            ArgOp::Gt => Self::Gt,
            ArgOp::Ge => Self::Ge,
            ArgOp::MaskedEq { mask } => Self::MaskedEq(mask),
        }
    }
}
