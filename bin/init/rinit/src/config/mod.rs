pub mod shared;
pub mod unit;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub unit_file_dir: std::path::PathBuf,
}
