use std::os::unix::process::CommandExt;

fn init(logger: &mut rinitlib::logger::KernelLogger) -> Result<(), String> {
    let selinux_fs_fd = rinitlib::mount_virtual_filesystem(c"selinuxfs")
        .map_err(|e| format!("Failed to mount selinuxfs on /mnt: {}", e))?;
    logger.info("Mounted selinuxfs on /mnt");
    let mut policy_file: std::fs::File = rinitlib::openat(
        std::os::fd::AsFd::as_fd(&selinux_fs_fd),
        c"/selinux/policy",
        rinitlib::linux_raw_sys::general::O_RDONLY,
    )
    .map_err(|e| format!("Failed to open policy: {e}"))?
    .into();
    let mut policy = Vec::<u8>::new();
    std::io::Read::read_to_end(&mut policy_file, &mut policy)
        .map_err(|e| format!("Failed to read policy: {e}"))?;
    let mut load_file: std::fs::File = rinitlib::openat(
        std::os::fd::AsFd::as_fd(&selinux_fs_fd),
        c"load",
        rinitlib::linux_raw_sys::general::O_WRONLY,
    )
    .map_err(|e| format!("Failed to open load policy file: {e}"))?
    .into();
    std::io::Write::write_all(&mut load_file, &policy)
        .map_err(|e| format!("Failed to load policy: {e}"))?;
    let proc_fs_fd = rinitlib::mount_virtual_filesystem(c"proc")
        .map_err(|e| format!("Failed to mount proc: {}", e))?;
    let mut self_attr_exec_file: std::fs::File = rinitlib::openat(
        std::os::fd::AsFd::as_fd(&proc_fs_fd),
        c"self/attr/exec",
        rinitlib::linux_raw_sys::general::O_WRONLY,
    )
    .map_err(|e| format!("Failed to open self/attr/exec: {e}"))?
    .into();
    std::io::Write::write_all(
        &mut self_attr_exec_file,
        b"rinit:rinit:rinit:s0",
    )
    .map_err(|e| format!("Failed to write exec context: {}", e))?;

    logger.info("Executing /sbin/rinit");
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let err = std::process::Command::new("/sbin/rinit").args(args).exec();
    Err(format!("Failed to start rinit: {}", err))
}

fn main() {
    let mut logger =
        match rinitlib::logger::KernelLogger::new("bootstrap-selinux") {
            Ok(l) => l,
            Err(e) => {
                std::process::exit(e.raw_os_error().unwrap_or(255));
            }
        };
    logger.info(&format!("env: {:?}", std::env::vars()));
    logger.info(&format!("arguments: {:?}", std::env::args()));
    if let Err(e) = init(&mut logger) {
        logger.error(&e);
    };
    rinitlib::loop_forever()
}
