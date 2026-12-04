use crate::server::{request::Request, response::Response};
use std::net::{SocketAddrV4, TcpListener, TcpStream};

use crate::{config::Config, server::client::Clients};

mod client;
pub mod request;
pub mod response;

#[derive(Debug)]
pub struct Server {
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
        .unwrap_or_else(|_| {
            panic!(
                "<2>Nie można przypisać adresu {}:{}",
                config.network.host, config.network.port
            )
        });
        let clients = Clients::new(config);
        Self { listener, clients }
    }

    pub fn run(&self) {
        eprintln!(
            "<6>MacVicto uruchomiony na {}",
            self.listener.local_addr().unwrap()
        );
        eprintln!("<6>Oczekiwanie na połączenia...");
        for incoming in self.listener.incoming() {
            match incoming {
                Ok(mut stream) => {
                    if let Err(e) = self.handle_connection(&mut stream) {
                        eprintln!("<3>Błąd połączenia: {e}");
                    }
                }
                Err(e) => eprintln!("<3>Błąd akceptowania połączenia: {e}"),
            }
        }
    }

    fn handle_connection(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        let request = Request::from_stream(stream)?;
        eprintln!("<6>Odebrano żądanie: {} {}", request.method, request.path);
        let response = self.route(&request);
        response.send(stream)?;
        eprintln!(
            "<6>Wysyłanie odpowiedzi: {} {}",
            response.status, response.reason
        );
        Ok(())
    }
    fn route(&self, request: &Request) -> Response {
        match (request.method.as_str(), request.path.as_str()) {
            ("GET", "/heatmap") => {
                let heatmap = match self.clients.forgejo.get_heatmap("polando")
                {
                    Ok(heatmap) => heatmap,
                    Err(e) => {
                        eprintln!("<3>Błąd pobierania heatmapy z Forgejo: {e}");
                        return Response {
                            status: 502,
                            reason: "Bad Gateway",
                            content_type: "text/plain",
                            body: "Bad Gateway".to_string(),
                        };
                    }
                };

                match heatmap.to_json(30, 6) {
                    Ok(json) => Response::json(json),
                    Err(e) => {
                        eprintln!("<3>Błąd konwersji heatmapy na JSON: {e}");
                        Response {
                            status: 500,
                            reason: "Internal Server Error",
                            content_type: "text/plain",
                            body: "Internal Server Error".to_string(),
                        }
                    }
                }
            }
            ("GET", "/wol/status") => {
                let status = self.clients.wol.devices_status();
                match serde_json::to_value(&status) {
                    Ok(j) => Response::json(j),
                    Err(e) => {
                        eprintln!("<3>Błąd konwersji wol status na JSON: {e}");
                        Response {
                            status: 500,
                            reason: "Internal Server Error",
                            content_type: "text/plain",
                            body: "Internal Server Error".to_string(),
                        }
                    }
                }
            }
            ("GET", "/wol/wake") => {
                let Some(dev_name) =
                    request.query.get("device").filter(|s| !s.is_empty())
                else {
                    return Response {
                        status: 400,
                        reason: "Bad Request",
                        content_type: "text/plain",
                        body: "Missing 'device' query parameter".to_string(),
                    };
                };

                match self.clients.wol.wake(dev_name) {
                    Ok(()) => Response::json(serde_json::json!({
                        "status": "ok",
                        "device": dev_name
                    })),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        Response {
                            status: 404,
                            reason: "Not Found",
                            content_type: "text/plain",
                            body: format!("Device '{dev_name}' not found"),
                        }
                    }
                    Err(e) => {
                        eprintln!(
                            "<3>Błąd wysyłania pakietu WoL dla '{dev_name}': {e}"
                        );
                        Response {
                            status: 500,
                            reason: "Internal Server Error",
                            content_type: "text/plain",
                            body: "Internal Server Error".to_string(),
                        }
                    }
                }
            }
            _ => {
                eprintln!(
                    "<4>Nieznany endpoint: {} {}",
                    request.method, request.path
                );

                Response {
                    status: 404,
                    reason: "Not Found",
                    content_type: "text/plain",
                    body: "Not Found".to_string(),
                }
            }
        }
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
