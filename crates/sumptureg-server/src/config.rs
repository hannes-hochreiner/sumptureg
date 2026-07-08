use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub bind_address: String,
    #[serde(default)]
    pub trust_real_ip: bool,
    pub users: Vec<UserConfig>,
}

#[derive(Debug, Deserialize)]
pub struct UserConfig {
    pub name: String,
    pub user_id: String,
    pub devices: Vec<DeviceConfig>,
}

#[derive(Debug, Deserialize)]
pub struct DeviceConfig {
    pub ip: String,
    pub client_id: String,
}

impl Config {
    pub fn load(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {path}: {e}"))?;
        toml::from_str(&text).map_err(|e| format!("cannot parse {path}: {e}"))
    }
}
