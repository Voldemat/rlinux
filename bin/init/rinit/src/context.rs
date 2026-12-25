#[derive(Debug, Clone)]
pub struct Context {
    pub config: std::sync::Arc<super::config::Config>,
    pub logger:
        std::sync::Arc<tokio::sync::Mutex<rinitlib::logger::KernelLogger>>,
    pub cgroup_fs_fd: std::sync::Arc<std::os::fd::OwnedFd>,
    pub proc_fs_fd: std::sync::Arc<std::os::fd::OwnedFd>,
}
