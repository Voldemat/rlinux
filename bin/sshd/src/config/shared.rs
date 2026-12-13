#[derive(serde::Deserialize)]
pub struct OTPConfig {
    #[serde(with = "humantime_serde")]
    pub step_duration: std::time::Duration,
    pub length: u8,
    pub max_attempts: u8,
}
