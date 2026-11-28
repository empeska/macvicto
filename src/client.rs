use std::net::{SocketAddrV4, TcpStream};
use std::io::{Read, Write};

use crate::{
    config::Config,
    forgejo::heatmap::Heatmap,
};

pub struct Clients {
    forgejo: ForgejoClient,
}

pub struct ForgejoClient {
    address: SocketAddrV4,
}

impl<'a> Clients {
    pub fn new(config: &Config) -> Self{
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
        let port = config.services["forgejo"]
            .port;
        Self { address: SocketAddrV4::new(ip, port) }
    }

    pub fn get_heatmap(&self, days: u16, username: &str) -> std::io::Result<Heatmap> {
        // Request do serwera Forgejo
        let path = format!("/api/v1/users/{username}/heatmap");
        let srv_response = self.request(&path)?;

        todo!("Heatmap.from_json który tworzy heatmape i struct HttpResponse");
    }

    fn request(&self, path: &str) -> std::io::Result<String> {
        let mut response = String::new();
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

        stream.read_to_string(&mut response)?;
        Ok(response)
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
            address: SocketAddrV4::new(ip.parse().unwrap(), port) 
        };
        dbg!(forgejo_client.request("/api/v1/users/polando/heatmap").expect("Błąd połączenia"));
    }
}
