pub struct Pipe {
    pub reader: std::os::fd::OwnedFd,
    pub writer: std::os::fd::OwnedFd,
}

fn create_pipe_with_cloexec() -> std::io::Result<Pipe> {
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
    Ok(Pipe {
        reader: unsafe { std::os::fd::FromRawFd::from_raw_fd(fds[0]) },
        writer: unsafe { std::os::fd::FromRawFd::from_raw_fd(fds[1]) },
    })
}

pub struct ParentPipeEnds {
    pub ready_reader: tokio::net::unix::pipe::Receiver,
    pub go_writer: tokio::net::unix::pipe::Sender,
    pub err_reader: tokio::net::unix::pipe::Receiver,
    pub logs_reader: tokio::net::unix::pipe::Receiver,
}

pub struct ChildPipeEnds {
    pub ready_writer: std::os::fd::RawFd,
    pub go_reader: std::os::fd::RawFd,
    pub err_writer: std::os::fd::RawFd,
    pub logs_writer: std::os::fd::RawFd,
}

pub struct Pipes {
    pub ready: Pipe,
    pub go: Pipe,
    pub err: Pipe,
    pub logs: Pipe,
}

impl Pipes {
    pub fn new() -> Result<Pipes, String> {
        Ok(Pipes {
            ready: create_pipe_with_cloexec().map_err(|e| {
                format!("Failed to create pipe with cloexec: {e}")
            })?,
            go: create_pipe_with_cloexec().map_err(|e| {
                format!("Failed to create pipe with cloexec: {e}")
            })?,
            err: create_pipe_with_cloexec().map_err(|e| {
                format!("Failed to create pipe with cloexec: {e}")
            })?,
            logs: create_pipe_with_cloexec().map_err(|e| {
                format!("Failed to create pipe with cloexec: {e}")
            })?,
        })
    }

    pub fn into_parent_ends(self) -> Result<ParentPipeEnds, String> {
        Ok(ParentPipeEnds {
            ready_reader: tokio::net::unix::pipe::Receiver::from_owned_fd(
                self.ready.reader,
            )
            .map_err(|e| {
                format!(
                    "Failed to create tokio Receiver from ready reader fd: {e}"
                )
            })?,
            go_writer: tokio::net::unix::pipe::Sender::from_owned_fd(
                self.go.writer,
            )
            .map_err(|e| {
                format!("Failed to convert go writer fd to tokio Sender: {e}")
            })?,
            err_reader: tokio::net::unix::pipe::Receiver::from_owned_fd(
                self.err.reader,
            )
            .map_err(|e| {
                format!(
                    "Failed to convert err reader fd to tokio Receiver: {e}"
                )
            })?,
            logs_reader: tokio::net::unix::pipe::Receiver::from_owned_fd(
                self.logs.reader,
            )
            .map_err(|e| {
                format!(
                    "Failed to convert logs reader fd to tokio Receiver: {e}"
                )
            })?,
        })
    }

    pub fn into_child_ends(
        self,
    ) -> Result<ChildPipeEnds, rinitlib::syscalls::Errno> {
        Ok(ChildPipeEnds {
            ready_writer: std::os::fd::IntoRawFd::into_raw_fd(
                self.ready.writer,
            ),
            go_reader: std::os::fd::IntoRawFd::into_raw_fd(self.go.reader),
            err_writer: std::os::fd::IntoRawFd::into_raw_fd(self.err.writer),
            logs_writer: std::os::fd::IntoRawFd::into_raw_fd(self.logs.writer),
        })
    }
}
