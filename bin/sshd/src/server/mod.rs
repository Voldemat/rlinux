mod handler;
mod otp;

#[derive(Clone)]
pub struct Server {
    config: std::sync::Arc<super::config::runtime::Config>,
    last_otp_step: std::sync::Arc<
        tokio::sync::Mutex<std::collections::HashMap<String, u64>>,
    >,
}

impl Server {
    pub fn new(conf: std::sync::Arc<super::config::runtime::Config>) -> Self {
        Self {
            config: conf,
            last_otp_step: Default::default(),
        }
    }

    pub async fn serve(self, listeners: Vec<tokio::net::TcpListener>) {
        let mut set = tokio::task::JoinSet::new();
        for listener in listeners {
            set.spawn(Self::accept_loop(self.clone(), listener));
        }
        while let Some(res) = set.join_next().await {
            eprintln!("accept loop ended: {res:?}");
        }
    }

    async fn accept_loop(mut self, listener: tokio::net::TcpListener) {
        let nodelay = self.config.ssh.nodelay;
        loop {
            let (stream, peer) = match listener.accept().await {
                Ok(conn) => conn,
                Err(e) => {
                    // EMFILE/ECONNABORTED etc.: back off and keep the listener alive
                    eprintln!("accept failed: {e}");
                    tokio::time::sleep(std::time::Duration::from_millis(100))
                        .await;
                    continue;
                }
            };
            if nodelay {
                let _ = stream.set_nodelay(true);
            }
            let handler =
                russh::server::Server::new_client(&mut self, Some(peer));
            let ssh_config = self.config.ssh.clone();
            tokio::spawn(async move {
                match russh::server::run_stream(ssh_config, stream, handler)
                    .await
                {
                    Ok(session) => {
                        if let Err(e) = session.await {
                            eprintln!("session {peer} ended with error: {e:?}");
                        }
                    }
                    Err(e) => {
                        eprintln!("session setup with {peer} failed: {e:?}")
                    }
                }
            });
        }
    }
}

impl russh::server::Server for Server {
    type Handler = handler::ClientHandler;

    fn new_client(
        &mut self,
        peer_addr: Option<std::net::SocketAddr>,
    ) -> Self::Handler {
        handler::ClientHandler::new(
            self.config.clone(),
            self.last_otp_step.clone(),
            peer_addr.unwrap(),
        )
    }

    fn handle_session_error(
        &mut self,
        _error: <Self::Handler as russh::server::Handler>::Error,
    ) {
        eprintln!("Session error: {_error:#?}");
    }
}
