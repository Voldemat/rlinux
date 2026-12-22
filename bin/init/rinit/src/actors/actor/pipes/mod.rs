fn pipe_cloexec()
-> std::io::Result<(std::os::fd::OwnedFd, std::os::fd::OwnedFd)> {
    let mut fds = [0; 2];
    if let Err(e) = unsafe {
        rinitlib::syscalls::syscall2(
            rinitlib::syscalls::Sysno::pipe2,
            fds.as_mut_ptr() as usize,
            rinitlib::linux_raw_sys::general::O_CLOEXEC as usize,
        )
    } {
        return Err(std::io::Error::from_raw_os_error(e.into_raw()));
    }
    Ok(unsafe {
        (
            <std::os::fd::OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(
                fds[0],
            ),
            <std::os::fd::OwnedFd as std::os::fd::FromRawFd>::from_raw_fd(
                fds[1],
            ),
        )
    })
}

pub fn create_read_pipe()
-> std::io::Result<(tokio::net::unix::pipe::Receiver, std::os::fd::OwnedFd)> {
    let (fd_r, fd_w) = pipe_cloexec()?;
    Ok((tokio::net::unix::pipe::Receiver::from_owned_fd(fd_r)?, fd_w))
}

pub fn create_write_pipe()
-> std::io::Result<(std::os::fd::OwnedFd, tokio::net::unix::pipe::Sender)> {
    let (fd_r, fd_w) = pipe_cloexec()?;
    Ok((fd_r, tokio::net::unix::pipe::Sender::from_owned_fd(fd_w)?))
}
