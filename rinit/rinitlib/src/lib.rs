pub mod logger;
pub use libc;

pub fn loop_forever() -> ! {
    loop {
        std::thread::park()
    }
}

pub fn mount_virtual_filesystem(
    target: &std::ffi::CStr,
    fstype: &std::ffi::CStr,
) -> Result<(), std::io::Error> {
    let status = unsafe {
        libc::mount(
            std::ptr::null(),
            target.as_ptr(),
            fstype.as_ptr(),
            libc::MS_NOEXEC
                | libc::MS_NODEV
                | libc::MS_NOATIME
                | libc::MS_NOSUID,
            std::ptr::null(),
        )
    };
    if status != 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub fn unmount(target: &std::ffi::CStr) -> Result<(), std::io::Error> {
    let status = unsafe { libc::umount(target.as_ptr()) };
    if status != 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}
