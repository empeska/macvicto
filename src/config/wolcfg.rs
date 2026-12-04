use serde::{Deserialize, Deserializer};
use std::{net::IpAddr, str::FromStr};
use wol::MacAddress;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WoLDevice {
    pub ip: IpAddr,
    #[serde(deserialize_with = "deserialize_mac_address")]
    pub mac: MacAddress,
}

fn deserialize_mac_address<'de, D>(
    deserializer: D,
) -> Result<MacAddress, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    MacAddress::from_str(&s).map_err(serde::de::Error::custom)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_deserialization() {
        let toml = r#"ip = "127.0.0.1"
            mac = "b4:2e:99:1f:9a:56""#;
        let device: WoLDevice =
            toml::from_str(toml).expect("Nie udało się zdeserializować");
        assert_eq!(device.mac, [180, 46, 153, 31, 154, 86].into())
    }
}
