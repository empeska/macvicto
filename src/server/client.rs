use std::io::{Read, Write};
use std::net::{SocketAddrV4, TcpStream};

use crate::server::client::wolclient::WoLClient;
use crate::{config::Config, forgejo::heatmap::Heatmap};

mod wolclient;

#[derive(Debug)]
pub struct Clients {
    pub forgejo: ForgejoClient,
    pub wol: WoLClient,
}

#[derive(Debug)]
pub struct ForgejoClient {
    address: SocketAddrV4,
}

impl Clients {
    pub fn new(config: &Config) -> Self {
        Self {
            forgejo: ForgejoClient::new(config),
            wol: WoLClient::new(config),
        }
    }
}

impl ForgejoClient {
    pub fn new(config: &Config) -> Self {
        let ip = config.services["forgejo"]
            .host
            .parse()
            .expect("<2>Błędny adres IP serwera Forgejo");
        let port = config.services["forgejo"].port;
        Self {
            address: SocketAddrV4::new(ip, port),
        }
    }

    pub fn get_heatmap(
        &self,
        username: &str,
    ) -> Result<Heatmap, Box<dyn std::error::Error>> {
        eprintln!("<7>Pobieranie heatmapy użytkownika {username}");

        let path = format!("/api/v1/users/{username}/heatmap");
        let response = self.request(&path)?;

        if !response.status().is_success() {
            return Err(
                format!("Forgejo zwróciło HTTP {}", response.status()).into()
            );
        }

        let mut heatmap = Heatmap::new();
        heatmap.add_json(response.body())?;

        eprintln!("<7>Poprawnie pobrano heatmapę użytkownika {username}");

        Ok(heatmap)
    }

    fn request(
        &self,
        path: &str,
    ) -> Result<http::Response<String>, Box<dyn std::error::Error>> {
        eprintln!("<7>Łączenie z Forgejo: {}{}", self.address, path);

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

        eprintln!("<7>Forgejo odpowiedziało: {}", response.status());

        Ok(response)
    }

    fn parse_response(
        raw: &str,
    ) -> Result<http::Response<String>, Box<dyn std::error::Error>> {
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

        let status = http::StatusCode::from_bytes(
            parts.next().ok_or("Missing status code")?.as_bytes(),
        )?;

        let mut builder =
            http::Response::builder().version(version).status(status);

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
