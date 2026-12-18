#[derive(Debug, Clone)]
pub struct Context {
    pub config: std::sync::Arc<super::config::Config>,
    pub logger:
        std::sync::Arc<tokio::sync::Mutex<rinitlib::logger::KernelLogger>>,
}
