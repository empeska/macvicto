use std::io::{Read, Write};
use std::net::{SocketAddrV4, TcpStream};

use crate::{config::Config, forgejo::heatmap::Heatmap};

#[derive(Debug)]
pub struct Clients {
    forgejo: ForgejoClient,
}

#[derive(Debug)]
pub struct ForgejoClient {
    address: SocketAddrV4,
}

impl<'a> Clients {
    pub fn new(config: &Config) -> Self {
        Self {
            forgejo: ForgejoClient::new(&config),
        }
    }
}

impl ForgejoClient {
    pub fn new(config: &Config) -> Self {
        let ip = config.services["forgejo"]
            .host
            .parse()
            .expect("Invalid Forgejo IP");
        let port = config.services["forgejo"].port;
        Self {
            address: SocketAddrV4::new(ip, port),
        }
    }

    pub fn get_heatmap(&self, username: &str) -> Heatmap {
        // Request do serwera Forgejo
        let path = format!("/api/v1/users/{username}/heatmap");
        let srv_response = match self.request(&path) {
            Ok(response) => response,
            Err(e) => {
                eprintln!(
                    "<3>Próba otrzymania odpowiedzi z Forgejo skończyła się niepowodzeniem: {e}"
                );
                return Heatmap::default();
            }
        };

        let mut heatmap = Heatmap::new();
        if let Err(e) = heatmap.add_json(&srv_response.into_body()) {
            eprintln!("<3>Próba konwersji json na heatmap się nie powiodła: {e}");
            return Heatmap::default();
        };
        heatmap
    }

    fn request(&self, path: &str) -> Result<http::Response<String>, Box<dyn std::error::Error>> {
        let mut buf = String::new();
        let mut stream = TcpStream::connect(self.address)?;

        write!(
            stream,
            "GET {path} HTTP/1.1\r\n\
             Host: {}\r\n\
             Accept: application/json\r\n\
             Connection: close\r\n\
             \r\n",
            self.address
        )?;

        stream.read_to_string(&mut buf)?;
        let response = Self::parse_response(&buf)?;
        Ok(response)
    }
    fn parse_response(raw: &str) -> Result<http::Response<String>, Box<dyn std::error::Error>> {
        let (head, body) = raw
            .split_once("\r\n\r\n")
            .ok_or("Missing header/body separator")?;

        let mut lines = head.split("\r\n");

        // Status line
        let status_line = lines.next().ok_or("Missing status line")?;
        let mut parts = status_line.splitn(3, ' ');

        let version = match parts.next().ok_or("Missing HTTP version")? {
            "HTTP/1.0" => http::Version::HTTP_10,
            "HTTP/1.1" => http::Version::HTTP_11,
            _ => return Err("Unsupported HTTP version".into()),
        };

        let status =
            http::StatusCode::from_bytes(parts.next().ok_or("Missing status code")?.as_bytes())?;

        let mut builder = http::Response::builder().version(version).status(status);

        // Headers
        for line in lines {
            let (name, value) = line.split_once(':').ok_or("Invalid header")?;

            builder = builder.header(name.trim(), value.trim());
        }

        Ok(builder.body(body.to_string())?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_homeserver_connection() {
        let ip = "100.98.247.8";
        let port = 3000;
        let forgejo_client = ForgejoClient {
            address: SocketAddrV4::new(ip.parse().unwrap(), port),
        };
        dbg!(
            forgejo_client
                .request("/api/v1/users/polando/heatmap")
                .expect("Błąd połączenia")
        );
    }

    #[test]
    fn get_heatmap() {
        let ip = "100.98.247.8";
        let port = 3000;
        let forgejo_client = ForgejoClient {
            address: SocketAddrV4::new(ip.parse().unwrap(), port),
        };
        dbg!(forgejo_client.get_heatmap("polando"));
    }
}
