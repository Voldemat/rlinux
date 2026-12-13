pub struct AuthenticationState {
    pub username: String,
    pub failed_otp_attempts: u8,
}

pub struct ClientHandler {
    config: std::sync::Arc<crate::config::runtime::Config>,
    last_otp_step: std::sync::Arc<
        tokio::sync::Mutex<std::collections::HashMap<String, u64>>,
    >,
    peer_addr: std::net::SocketAddr,
    authentication_state: Option<AuthenticationState>,
}

impl ClientHandler {
    pub fn new(
        config: std::sync::Arc<crate::config::runtime::Config>,
        last_otp_step: std::sync::Arc<
            tokio::sync::Mutex<std::collections::HashMap<String, u64>>,
        >,
        peer_addr: std::net::SocketAddr,
    ) -> Self {
        Self {
            config,
            last_otp_step,
            peer_addr,
            authentication_state: None,
        }
    }
}

impl russh::server::Handler for ClientHandler {
    type Error = russh::Error;

    async fn channel_open_session(
        &mut self,
        _: russh::Channel<russh::server::Msg>,
        reply: russh::server::ChannelOpenHandle,
        _: &mut russh::server::Session,
    ) -> Result<(), Self::Error> {
        reply.accept().await;
        Ok(())
    }

    async fn auth_publickey_offered(
        &mut self,
        user: &str,
        offer: russh::server::PublicKeyOffer<'_>,
    ) -> Result<russh::server::Auth, Self::Error> {
        if self
            .config
            .user_registry
            .is_authorized_key(user, offer.public_key)
        {
            Ok(russh::server::Auth::Accept)
        } else {
            Ok(russh::server::Auth::reject())
        }
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        key: russh::server::VerifiedPublicKey<'_>,
    ) -> Result<russh::server::Auth, Self::Error> {
        if !self
            .config
            .user_registry
            .is_authorized_key(user, key.public_key)
        {
            return Ok(russh::server::Auth::reject());
        }
        self.authentication_state = Some(AuthenticationState {
            username: user.to_owned(),
            failed_otp_attempts: 0,
        });
        Ok(russh::server::Auth::Reject {
            proceed_with_methods: Some(russh::MethodSet::from(
                &[russh::MethodKind::KeyboardInteractive][..],
            )),
            partial_success: true,
        })
    }

    async fn auth_keyboard_interactive<'a>(
        &'a mut self,
        user: &str,
        _submethods: &str,
        response: Option<russh::server::Response<'a>>,
    ) -> Result<russh::server::Auth, Self::Error> {
        let Some(authentication_state) = &mut self.authentication_state else {
            return Ok(russh::server::Auth::reject());
        };
        if authentication_state.username != user {
            return Ok(russh::server::Auth::reject());
        }

        let Some(mut response) = response else {
            return Ok(super::otp::otp_prompt());
        };

        let code = response
            .next()
            .map(|b| String::from_utf8_lossy(&b).trim().to_owned())
            .unwrap_or_default();

        if super::otp::verify_otp(
            &self.config.otp_config,
            &self.config.user_registry,
            &self.last_otp_step,
            user,
            &code,
        )
        .await
        {
            return Ok(russh::server::Auth::Accept);
        }

        authentication_state.failed_otp_attempts += 1;
        if authentication_state.failed_otp_attempts
            >= self.config.otp_config.max_attempts
        {
            return Err(russh::Error::Disconnect);
        }
        Ok(russh::server::Auth::Reject {
            proceed_with_methods: Some(russh::MethodSet::from(
                &[russh::MethodKind::KeyboardInteractive][..],
            )),
            partial_success: true,
        })
    }

    async fn auth_openssh_certificate(
        &mut self,
        _user: &str,
        _certificate: &russh::keys::Certificate,
    ) -> Result<russh::server::Auth, Self::Error> {
        Ok(russh::server::Auth::reject())
    }

    async fn data(
        &mut self,
        channel: russh::ChannelId,
        data: &[u8],
        session: &mut russh::server::Session,
    ) -> Result<(), Self::Error> {
        if data == [3] {
            return Err(russh::Error::Disconnect);
        }

        let data = format!("Got data: {}\r\n", String::from_utf8_lossy(data))
            .into_bytes();
        session.data(channel, data)?;
        Ok(())
    }
}
