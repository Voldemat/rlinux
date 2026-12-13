#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seccomp {
    pub default_action: SeccompAction,
    pub arch: Vec<SeccompArch>,
    #[serde(default)]
    pub flags: Vec<SeccompFlag>,
    pub rules: Vec<SeccompRule>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeccompAction {
    Allow,
    Log,           // allow, but log it: use while building the allowlist
    Errno(String), // { errno: EPERM }; turn the name into a number with libc
    Trap,
    KillThread,
    KillProcess,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeccompArch {
    Aarch64,
    X86_64,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeccompFlag {
    Tsync,
    Log,
    SpecAllow,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeccompRule {
    pub action: SeccompAction,
    pub syscalls: Vec<String>, // names; rinit resolves them for the target architecture
    #[serde(default)]
    pub args: Vec<ArgCondition>, // all must match (AND); use several rules for OR
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgCondition {
    pub index: u8, // 0..=5
    pub op: ArgOp,
    pub value: u64,
}

#[derive(Debug, serde::Deserialize)]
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

