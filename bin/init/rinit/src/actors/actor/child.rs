pub struct ExecArgs {
    pub path: std::ffi::CString,
    pub args: Vec<*const std::ffi::c_char>,
    pub env: Vec<*const std::ffi::c_char>,
    _args: Vec<std::ffi::CString>,
    _env: Vec<std::ffi::CString>,
}

impl TryFrom<&crate::config::shared::exec::Exec> for ExecArgs {
    type Error = std::ffi::NulError;

    fn try_from(
        value: &crate::config::shared::exec::Exec,
    ) -> Result<Self, std::ffi::NulError> {
        let path =
            std::ffi::CString::new(value.path.as_os_str().as_encoded_bytes())?;
        let args = value
            .args
            .iter()
            .map(|arg| std::ffi::CString::new(arg.as_str()))
            .collect::<Result<Vec<_>, _>>()?;
        let env = value
            .env
            .iter()
            .map(|(key, value)| {
                std::ffi::CString::new(format!("{}={}", key, value))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            args: std::iter::once(path.as_ptr())
                .chain(args.iter().map(|a| a.as_ptr()))
                .chain(std::iter::once(std::ptr::null()))
                .collect(),
            _args: args,
            path,
            env: env
                .iter()
                .map(|e| e.as_ptr())
                .chain(std::iter::once(std::ptr::null()))
                .collect(),
            _env: env,
        })
    }
}

fn write_fd(
    fd: std::os::fd::RawFd,
    buffer: &[u8],
) -> Result<(), rinitlib::syscalls::Errno> {
    unsafe {
        rinitlib::syscalls::syscall3(
            rinitlib::syscalls::Sysno::write,
            fd as usize,
            buffer.as_ptr() as usize,
            buffer.len(),
        )
        .map(|_| ())
    }
}

fn read_fd(fd: std::os::fd::RawFd) -> Result<(), rinitlib::syscalls::Errno> {
    let mut buffer: [u8; 1] = [0];
    unsafe {
        rinitlib::syscalls::syscall3(
            rinitlib::syscalls::Sysno::read,
            fd as usize,
            buffer.as_mut_ptr() as usize,
            buffer.len(),
        )
        .and_then(|s| {
            if s == 0 {
                Err(rinitlib::syscalls::Errno::EPIPE)
            } else {
                Ok(())
            }
        })
    }
}

fn execve(args: &ExecArgs) -> rinitlib::syscalls::Errno {
    unsafe {
        rinitlib::syscalls::syscall3(
            rinitlib::syscalls::Sysno::execve,
            args.path.as_ptr() as usize,
            args.args.as_ptr() as usize,
            args.env.as_ptr() as usize,
        )
        .unwrap_err_unchecked()
    }
}

fn setsid() -> Result<(), rinitlib::syscalls::Errno> {
    unsafe {
        rinitlib::syscalls::syscall0(rinitlib::syscalls::Sysno::setsid)
            .map(|_| ())
    }
}

fn close_range(
    first: usize,
    last: usize,
) -> Result<(), rinitlib::syscalls::Errno> {
    const CLOSE_RANGE_CLOEXEC: u32 = 1 << 2;
    unsafe {
        rinitlib::syscalls::syscall3(
            rinitlib::syscalls::Sysno::close_range,
            first,
            last,
            CLOSE_RANGE_CLOEXEC as usize,
        )
        .map(|_| ())
    }
}

fn dup3(
    oldfd: std::os::fd::RawFd,
    newfd: std::os::fd::RawFd,
) -> Result<(), rinitlib::syscalls::Errno> {
    unsafe {
        rinitlib::syscalls::syscall3(
            rinitlib::syscalls::Sysno::dup3,
            oldfd as usize,
            newfd as usize,
            0,
        )
        .map(|_| ())
    }
}

fn unshare_time_namespace() -> Result<(), rinitlib::syscalls::Errno> {
    unsafe {
        rinitlib::syscalls::syscall1(
            rinitlib::syscalls::Sysno::unshare,
            rinitlib::linux_raw_sys::general::CLONE_NEWTIME as usize,
        )
        .map(|_| ())
    }
}

fn configure(
    child_pipes: &super::pipes::ChildPipeEnds,
    stdin_fd: std::os::fd::OwnedFd,
    has_time_namespace: bool,
    seccomp_program: Option<*const std::ffi::c_void>,
) -> Result<(), rinitlib::syscalls::Errno> {
    if has_time_namespace {
        unshare_time_namespace()?;
    }
    write_fd(child_pipes.ready_writer, &[1])?;
    read_fd(child_pipes.go_reader)?;
    setsid()?;
    close_range(3, std::ffi::c_uint::MAX as usize)?;
    dup3(std::os::fd::IntoRawFd::into_raw_fd(stdin_fd), 0)?;
    dup3(child_pipes.logs_writer, 1)?;
    dup3(child_pipes.logs_writer, 2)?;
    let empty: u64 = 0;
    unsafe {
        rinitlib::syscalls::syscall4(
            rinitlib::syscalls::Sysno::rt_sigprocmask,
            rinitlib::linux_raw_sys::general::SIG_SETMASK as usize,
            &empty as *const _ as usize,
            0,
            8,
        )
    }?;
    let act = [0usize; 4];
    unsafe {
        rinitlib::syscalls::syscall4(
            rinitlib::syscalls::Sysno::rt_sigaction,
            rinitlib::linux_raw_sys::general::SIGPIPE as usize,
            act.as_ptr() as usize,
            0,
            8,
        )
    }?;
    if let Some(s_program) = seccomp_program {
        rinitlib::prctl(
            rinitlib::linux_raw_sys::prctl::PR_SET_NO_NEW_PRIVS,
            1,
            0,
            0,
            0
        )?;
        rinitlib::seccomp(
            rinitlib::linux_raw_sys::ptrace::SECCOMP_SET_MODE_FILTER,
            0,
            s_program,
        )?;
    }
    Ok(())
}

fn exit() -> ! {
    unsafe {
        let _ = rinitlib::syscalls::syscall1(
            rinitlib::syscalls::Sysno::exit_group,
            127,
        );
    }
    unreachable!()
}

pub fn main(
    exec_args: ExecArgs,
    pipes: super::pipes::Pipes,
    stdin_fd: std::os::fd::OwnedFd,
    has_time_namespace: bool,
    seccomp_program: Option<*const std::ffi::c_void>,
) -> ! {
    let err_writer_fd = std::os::fd::AsRawFd::as_raw_fd(&pipes.err.writer);
    let child_pipes = match pipes.into_child_ends() {
        Ok(p) => p,
        Err(err) => {
            let _ = write_fd(err_writer_fd, &err.into_raw().to_ne_bytes());
            exit();
        }
    };
    if let Err(err) =
        configure(&child_pipes, stdin_fd, has_time_namespace, seccomp_program)
    {
        let _ = write_fd(child_pipes.err_writer, &err.into_raw().to_ne_bytes());
        exit();
    }
    let err = execve(&exec_args);
    let _ = write_fd(child_pipes.err_writer, &err.into_raw().to_ne_bytes());
    exit()
}
