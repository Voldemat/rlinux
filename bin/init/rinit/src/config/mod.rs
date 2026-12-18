pub mod shared;
pub mod unit;

#[derive(Debug, serde::Deserialize)]
pub struct Config {
    pub unit_file_dir: std::path::PathBuf,
}
