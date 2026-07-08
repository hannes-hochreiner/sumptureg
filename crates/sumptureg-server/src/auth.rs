use std::{collections::HashMap, net::IpAddr};
use async_trait::async_trait;
use rustend_core::{ClientId, UserId};
use rustend_server::auth::{AuthError, AuthInfo, AuthProvider};
use uuid::Uuid;
use crate::config::Config;

pub struct IpAuthProvider {
    /// IP address → (ClientId, UserId)
    device_map: HashMap<IpAddr, (ClientId, UserId)>,
}

impl IpAuthProvider {
    pub fn from_config(config: &Config) -> Result<Self, String> {
        let mut device_map = HashMap::new();
        for user in &config.users {
            let user_id = Uuid::parse_str(&user.user_id)
                .map_err(|e| format!("invalid user_id for {}: {e}", user.name))?;
            let user_id = UserId(user_id);
            for device in &user.devices {
                let ip: IpAddr = device.ip.parse()
                    .map_err(|e| format!("invalid IP {} for {}: {e}", device.ip, user.name))?;
                let client_id = Uuid::parse_str(&device.client_id)
                    .map_err(|e| format!("invalid client_id for {}: {e}", user.name))?;
                device_map.insert(ip, (ClientId(client_id), user_id));
            }
        }
        Ok(Self { device_map })
    }
}

#[async_trait]
impl AuthProvider for IpAuthProvider {
    async fn authenticate(&self, ip: IpAddr) -> Result<AuthInfo, AuthError> {
        match self.device_map.get(&ip) {
            Some(&(client_id, user_id)) => Ok(AuthInfo {
                client_id,
                user_id,
                roles: vec!["writer".into()],
            }),
            None => Err(AuthError::Unauthenticated),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, DeviceConfig, UserConfig};

    fn make_config() -> Config {
        Config {
            database_url: "postgres://test".into(),
            bind_address: "0.0.0.0:3000".into(),
            trust_real_ip: false,
            users: vec![
                UserConfig {
                    name: "Alice".into(),
                    user_id: "aaaaaaaa-0000-0000-0000-000000000001".into(),
                    devices: vec![
                        DeviceConfig {
                            ip: "10.0.0.1".into(),
                            client_id: "bbbbbbbb-0000-0000-0000-000000000001".into(),
                        },
                    ],
                },
            ],
        }
    }

    #[tokio::test]
    async fn known_ip_returns_auth_info() {
        let provider = IpAuthProvider::from_config(&make_config()).unwrap();
        let ip: IpAddr = "10.0.0.1".parse().unwrap();
        let info = provider.authenticate(ip).await.unwrap();
        assert_eq!(
            info.user_id.0,
            Uuid::parse_str("aaaaaaaa-0000-0000-0000-000000000001").unwrap()
        );
        assert_eq!(
            info.client_id.0,
            Uuid::parse_str("bbbbbbbb-0000-0000-0000-000000000001").unwrap()
        );
        assert_eq!(info.roles, vec!["writer"]);
    }

    #[tokio::test]
    async fn unknown_ip_returns_unauthenticated() {
        let provider = IpAuthProvider::from_config(&make_config()).unwrap();
        let ip: IpAddr = "192.168.1.99".parse().unwrap();
        let result = provider.authenticate(ip).await;
        assert!(matches!(result, Err(AuthError::Unauthenticated)));
    }

    #[test]
    fn invalid_uuid_returns_error() {
        let mut config = make_config();
        config.users[0].user_id = "not-a-uuid".into();
        assert!(IpAuthProvider::from_config(&config).is_err());
    }
}
