pub mod time;

pub fn build_clone3_flags(
    conf: &crate::config::shared::namespaces::Namespaces,
) -> u32 {
    let mut flags: u32 = 0;
    if conf.cgroup.is_some() {
        flags |= rinitlib::linux_raw_sys::general::CLONE_NEWCGROUP;
    };
    if conf.user.is_some() {
        flags |= rinitlib::linux_raw_sys::general::CLONE_NEWUSER;
    };
    if conf.uts.is_some() {
        flags |= rinitlib::linux_raw_sys::general::CLONE_NEWUTS;
    };
    if conf.net.is_some() {
        flags |= rinitlib::linux_raw_sys::general::CLONE_NEWNET;
    };
    if conf.mount.is_some() {
        flags |= rinitlib::linux_raw_sys::general::CLONE_NEWNS;
    };
    if conf.pid.is_some() {
        flags |= rinitlib::linux_raw_sys::general::CLONE_NEWPID;
    };
    if conf.ipc.is_some() {
        flags |= rinitlib::linux_raw_sys::general::CLONE_NEWIPC;
    };
    flags
}
