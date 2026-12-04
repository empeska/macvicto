use std::{
    collections::HashMap,
    io::ErrorKind,
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream},
    process::Command,
    time::Duration,
};

use wol::MacAddress;

use crate::config::Config;

#[derive(Debug)]
pub struct WoLClient {
    devices: HashMap<String, WoLDevice>,
}

#[derive(Debug)]
struct WoLDevice {
    ip: IpAddr,
    mac: MacAddress,
}

impl WoLClient {
    pub fn new(config: &Config) -> Self {
        let mut devices: HashMap<String, WoLDevice> = HashMap::new();
        for dev in &config.wol {
            let wol_d = WoLDevice::new(dev.1.ip, dev.1.mac);
            devices.insert(dev.0.to_string(), wol_d);
        }
        Self { devices }
    }

    pub fn device_names(&self) -> Vec<&str> {
        self.devices.keys().map(String::as_str).collect()
    }
    pub fn is_online(&self, dev_name: &str) -> bool {
        // Offline jeżeli urządzenie nie istnieje
        let Some(dev) = self.devices.get(dev_name) else {
            return false;
        };
        let ip = dev.ip;
        // Port 22 bo zwykle dziala
        let socket = SocketAddr::new(ip, 22);
        // szybkie połączenie, jak refuse to znaczy ze jest online tez
        match TcpStream::connect_timeout(&socket, Duration::from_millis(250)) {
            Ok(_) => return true,
            Err(e) if e.kind() == ErrorKind::ConnectionRefused => return true,
            _ => {}
        };
        // Ping fallback
        Command::new("ping")
            .args(["-c", "1", "-W", "1", &ip.to_string()])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    pub fn devices_status(&self) -> HashMap<&str, bool> {
        let mut result = HashMap::new();
        for dev in self.device_names() {
            result.insert(dev, self.is_online(dev));
        }
        result
    }

    pub fn wake(&self, dev_name: &str) -> std::io::Result<()> {
        let broadcast_addr = (Ipv4Addr::BROADCAST, 9).into();
        let Some(device) = self.devices.get(dev_name) else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Device '{dev_name}' not found"),
            ));
        };
        wol::send_magic_packet(device.mac, None, broadcast_addr)?;
        Ok(())
    }
}

impl WoLDevice {
    pub fn new(ip: IpAddr, mac: MacAddress) -> Self {
        WoLDevice { ip, mac }
    }
}
