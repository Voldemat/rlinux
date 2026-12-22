pub mod logger;
pub use linux_raw_sys;
pub use syscalls;

pub fn loop_forever() -> ! {
    loop {
        std::thread::park()
    }
}

pub fn mount_virtual_filesystem(
    target: &std::ffi::CStr,
    fstype: &std::ffi::CStr,
) -> Result<(), std::io::Error> {
    unsafe {
        syscalls::syscall5(
            syscalls::Sysno::mount,
            0,
            target.as_ptr() as usize,
            fstype.as_ptr() as usize,
            (linux_raw_sys::general::MS_NOEXEC
                | linux_raw_sys::general::MS_NODEV
                | linux_raw_sys::general::MS_NOATIME
                | linux_raw_sys::general::MS_NOSUID) as usize,
            0,
        )
    }
    .map(|_| ())
    .map_err(|e| std::io::Error::from_raw_os_error(e.into_raw()))
}

pub fn unmount(target: &std::ffi::CStr) -> Result<(), std::io::Error> {
    unsafe {
        syscalls::syscall2(
            syscalls::Sysno::umount2,
            target.as_ptr() as usize,
            0 as usize,
        )
    }
    .map(|_| ())
    .map_err(|e| std::io::Error::from_raw_os_error(e.into_raw()))
}
