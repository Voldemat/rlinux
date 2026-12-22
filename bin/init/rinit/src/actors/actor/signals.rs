pub struct SignalsBlockGuard {
    old: rinitlib::linux_raw_sys::general::sigset_t,
}

impl SignalsBlockGuard {
    pub fn new() -> std::io::Result<Self> {
        unsafe {
            let all =
                rinitlib::linux_raw_sys::general::sigset_t { sig: [u64::MAX] };
            let mut old: rinitlib::linux_raw_sys::general::sigset_t =
                std::mem::zeroed();

            syscalls::syscall4(
                syscalls::Sysno::rt_sigprocmask,
                rinitlib::linux_raw_sys::general::SIG_SETMASK as usize,
                &all as *const _ as usize,
                &mut old as *mut _ as usize,
                std::mem::size_of::<rinitlib::linux_raw_sys::general::sigset_t>(
                ),
            )
            .map(|_| old)
        }
        .map(|old| Self { old })
        .map_err(|e| std::io::Error::from_raw_os_error(e.into_raw()))
    }
}

impl Drop for SignalsBlockGuard {
    fn drop(&mut self) {
        unsafe {
            syscalls::syscall4(
                syscalls::Sysno::rt_sigprocmask,
                rinitlib::linux_raw_sys::general::SIG_SETMASK as usize,
                &self.old as *const _ as usize,
                0,
                std::mem::size_of::<rinitlib::linux_raw_sys::general::sigset_t>(
                ),
            )
            .unwrap();
        }
    }
}
