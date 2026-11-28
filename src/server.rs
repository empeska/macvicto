use std::net::{SocketAddrV4, TcpListener};

use crate::{config::Config, server::client::Clients};

mod client;
pub mod request;
pub mod response;

#[derive(Debug)]
struct Server {
    listener: TcpListener,
    clients: Clients,
}

impl Server {
    pub fn new(config: &Config) -> Self {
        let listener = TcpListener::bind(SocketAddrV4::new(
            config
                .network
                .host
                .parse()
                .expect("<2>Błąd w konfiguracji adresu MacVicto"),
            config.network.port,
        ))
        .expect(&format!(
            "<2>Nie można przypisać adresu {}:{}",
            config.network.host, config.network.port
        ));
        let clients = Clients::new(config);
        Self { listener, clients }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{NetworkConfig, ServiceConfig};
    use std::collections::HashMap;

    #[test]
    fn check_constructor() {
        let config = Config {
            network: NetworkConfig {
                host: "127.0.0.1".to_string(),
                port: 0,
            },
            services: HashMap::from([(
                "forgejo".to_string(),
                ServiceConfig {
                    host: "100.98.247.8".to_string(),
                    port: 3000,
                    ..Default::default()
                },
            )]),
            ..Default::default()
        };
        let server = Server::new(&config);
        dbg!(server);
    }
}
