pub fn otp_prompt() -> russh::server::Auth {
    russh::server::Auth::Partial {
        name: std::borrow::Cow::Borrowed("OTP"),
        instructions: std::borrow::Cow::Borrowed(""),
        prompts: std::borrow::Cow::Owned(vec![(
            std::borrow::Cow::Borrowed("Verification code: "),
            false,
        )]),
    }
}

pub fn load_totp(
    config: &crate::config::shared::OTPConfig,
    user_manager: &crate::config::runtime::user_registry::UserRegistry,
    user: &str,
) -> Option<totp_rs::Totp> {
    let Some(secret) = user_manager.get_otp_secret(user) else {
        return None;
    };
    totp_rs::Builder::new()
        .with_algorithm(totp_rs::Algorithm::SHA256)
        .with_digits(config.length)
        .with_skew(1)
        .with_step_duration(config.step_duration.as_secs())
        .with_secret(secret.clone())
        .build()
        .ok()
}

pub async fn verify_otp(
    config: &crate::config::shared::OTPConfig,
    user_manager: &crate::config::runtime::user_registry::UserRegistry,
    last_otp_step: &tokio::sync::Mutex<std::collections::HashMap<String, u64>>,
    user: &str,
    code: &str,
) -> bool {
    if code.len() != config.length as usize
        || !code.bytes().all(|c| c.is_ascii_digit())
    {
        return false;
    }
    let Some(totp) = load_totp(config, user_manager, user) else {
        return false;
    };
    let Ok(now) =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
    else {
        return false;
    };
    let Some(step) = totp.check(code, now.as_secs()) else {
        return false;
    };
    let mut last = last_otp_step.lock().await;
    if last.get(user).is_some_and(|&prev| step <= prev) {
        return false;
    }
    last.insert(user.to_owned(), step);
    true
}
