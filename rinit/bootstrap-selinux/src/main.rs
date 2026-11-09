use std::{io::Write, os::unix::process::CommandExt};

fn init(logger: &mut rinitlib::logger::KernelLogger) -> Result<(), String> {
    rinitlib::mount_virtual_filesystem(c"/mnt", c"selinuxfs")
        .map_err(|e| format!("Failed to mount selinuxfs on /mnt: {}", e))?;
    logger.info("Mounted selinuxfs on /mnt");
    std::fs::write("/mnt/enforce", "1")
        .map_err(|e| format!("Failed to set selinux enforce mode: {}", e))?;
    let policy = std::fs::read("/selinux/policy")
        .map_err(|e| format!("Failed to read /selinux/policy: {}", e))?;
    std::fs::write("/mnt/load", policy)
        .map_err(|e| format!("Failed to load /selinux/policy: {}", e))?;

    rinitlib::unmount(c"/mnt")
        .map_err(|e| format!("Failed to unmount selinuxfs: {}", e))?;
    logger.info("Unmounted selinuxfs");

    rinitlib::mount_virtual_filesystem(c"/mnt", c"proc")
        .map_err(|e| format!("Failed to mount proc: {}", e))?;

    logger.info("Mounted procfs on /mnt");
    std::fs::OpenOptions::new()
        .write(true)
        .open("/mnt/self/attr/exec")
        .map_err(|e| format!("Failed to open /mnt/self/attr/exec: {}", e))?
        .write_all("rinit:rinit:rinit:s0".as_bytes())
        .map_err(|e| format!("Failed to set exec context: {}", e))?;
    rinitlib::unmount(c"/mnt")
        .map_err(|e| format!("Failed to unmount procfs: {}", e))?;
    logger.info("Unmounted procfs");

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
                println!("Failed to open kernel logger: {}", e);
                return;
            }
        };
    logger.info(&format!("env: {:?}", std::env::vars()));
    logger.info(&format!("arguments: {:?}", std::env::args()));
    if let Err(e) = init(&mut logger) {
        logger.error(&e);
    };
    rinitlib::loop_forever()
}
