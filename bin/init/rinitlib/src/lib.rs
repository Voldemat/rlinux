pub mod logger;
pub use linux_raw_sys;
pub use syscalls;

pub fn loop_forever() -> ! {
    loop {
        std::thread::park()
    }
}

pub fn fsopen(
    fstype: &std::ffi::CStr,
) -> Result<std::os::fd::OwnedFd, std::io::Error> {
    unsafe {
        syscalls::syscall2(
            syscalls::Sysno::fsopen,
            fstype.as_ptr() as usize,
            linux_raw_sys::general::FSOPEN_CLOEXEC as usize,
        )
    }
    .map(|fd| unsafe {
        std::os::fd::FromRawFd::from_raw_fd(fd as std::os::fd::RawFd)
    })
    .map_err(|e| std::io::Error::from_raw_os_error(e.into_raw()))
}

pub fn fsconfig(fd: std::os::fd::BorrowedFd<'_>) -> Result<(), std::io::Error> {
    unsafe {
        syscalls::syscall5(
            syscalls::Sysno::fsconfig,
            std::os::fd::AsRawFd::as_raw_fd(&fd) as usize,
            linux_raw_sys::general::fsconfig_command::FSCONFIG_CMD_CREATE
                as usize,
            0,
            0,
            0,
        )
    }
    .map(|_| ())
    .map_err(|e| std::io::Error::from_raw_os_error(e.into_raw()))
}

pub fn fsmount(
    fs_fd: std::os::fd::OwnedFd,
) -> Result<std::os::fd::OwnedFd, std::io::Error> {
    unsafe {
        syscalls::syscall3(
            syscalls::Sysno::fsmount,
            std::os::fd::AsRawFd::as_raw_fd(&fs_fd) as usize,
            linux_raw_sys::general::FSMOUNT_CLOEXEC as usize,
            0,
        )
    }
    .map(|fd| unsafe {
        std::os::fd::FromRawFd::from_raw_fd(fd as std::os::fd::RawFd)
    })
    .map_err(|e| std::io::Error::from_raw_os_error(e.into_raw()))
}

pub fn mount_virtual_filesystem(
    fstype: &std::ffi::CStr,
) -> Result<std::os::fd::OwnedFd, std::io::Error> {
    let fs_fd = fsopen(fstype)?;
    fsconfig(std::os::fd::AsFd::as_fd(&fs_fd))?;
    fsmount(fs_fd)
}

pub fn openat(
    fs_fd: std::os::fd::BorrowedFd<'_>,
    path: &std::ffi::CStr,
    flags: u32,
) -> Result<std::os::fd::OwnedFd, std::io::Error> {
    unsafe {
        syscalls::syscall4(
            syscalls::Sysno::openat,
            std::os::fd::AsRawFd::as_raw_fd(&fs_fd) as usize,
            path.as_ptr() as usize,
            (flags | linux_raw_sys::general::O_CLOEXEC) as usize,
            0,
        )
        .map(|fd| std::os::fd::FromRawFd::from_raw_fd(fd as std::os::fd::RawFd))
        .map_err(|e| std::io::Error::from_raw_os_error(e.into_raw()))
    }
}

pub fn mkdirat(
    fs_fd: std::os::fd::BorrowedFd<'_>,
    path: &std::ffi::CStr,
    flags: u32,
) -> Result<(), syscalls::Errno> {
    unsafe {
        syscalls::syscall3(
            syscalls::Sysno::mkdirat,
            std::os::fd::AsRawFd::as_raw_fd(&fs_fd) as usize,
            path.as_ptr() as usize,
            flags as usize,
        )
        .map(|_| ())
    }
}

pub fn fchmodat(
    dir: std::os::fd::BorrowedFd<'_>,
    path: &std::ffi::CStr,
    mode: u32,
) -> Result<(), std::io::Error> {
    unsafe {
        syscalls::syscall4(
            syscalls::Sysno::fchmodat,
            std::os::fd::AsRawFd::as_raw_fd(&dir) as usize,
            path.as_ptr() as usize,
            mode as usize,
            0,
        )
    }
    .map(|_| ())
    .map_err(|e| std::io::Error::from_raw_os_error(e.into_raw()))
}

pub fn prctl(
    option: u32,
    arg2: usize,
    arg3: usize,
    arg4: usize,
    arg5: usize,
) -> Result<(), syscalls::Errno> {
    unsafe {
        syscalls::syscall5(
            syscalls::Sysno::prctl,
            option as usize,
            arg2,
            arg3,
            arg4,
            arg5,
        )
        .map(|_| ())
    }
}

pub fn seccomp(
    operation: u32,
    flags: u32,
    args: *const std::ffi::c_void,
) -> Result<(), syscalls::Errno> {
    unsafe {
        syscalls::syscall3(
            syscalls::Sysno::seccomp,
            operation as usize,
            flags as usize,
            args as usize,
        )
        .map(|_| ())
    }
}
