use crate::config::Config;
use crate::{
    forgejo::heatmap::Heatmap,
    server::{request::Request, response::Response},
};
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};
mod config;
mod forgejo;
mod server;

fn main() {
    let config = config::Config::build();
    let addr = format!("{}:{}", config.network.host, config.network.port);
    let listener = TcpListener::bind(&addr).unwrap();

    eprintln!("<6>Nasjuchuje na http://{addr}");
    for stream in listener.incoming() {
        let stream = stream.unwrap();

        println!("Connection established!");
        if let Err(e) = handle_connection(stream, &config) {
            eprintln!("Request error: {e}");
        }
    }
}

// TODO potrzebna MEGA REFAKTORYZACJA!!!
fn handle_connection(mut client: TcpStream, config: &config::Config) -> std::io::Result<()> {
    let request = Request::from_stream(&mut client)?;
    if request.method != "GET" {
        return Response::method_not_allowed().send(&mut client);
    }

    let (path, params) = (request.path, request.query);

    if path != "/forgejo/heatmap" {
        return Response::not_found().send(&mut client);
    }

    let days = params
        .get("days")
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(28);

    let levels = params
        .get("levels")
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(5);

    // Pobierz heatmapę z Forgejo
    let mut forgejo = TcpStream::connect((
        config.services["forgejo"].host.as_str(),
        config.services["forgejo"].port,
    ))?;

    write!(
        forgejo,
        "GET /api/v1/users/polando/heatmap HTTP/1.1\r\n\
        Host: {}\r\n\
        Accept: application/json\r\n\
        Connection: close\r\n\
        \r\n",
        config.services["forgejo"].host
    )?;

    let mut response = Vec::new();
    forgejo.read_to_end(&mut response)?;

    let response = String::from_utf8_lossy(&response);

    let forgejo_json = response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body)
        .ok_or_else(|| std::io::Error::other("Invalid Forgejo response"))?;

    // Przekonwertuj dane Forgejo na swoją strukturę
    let mut heatmap = Heatmap::new();

    if let Err(e) = heatmap.add_json(&forgejo_json) {
        eprintln!("Heatmap parsing error: {e}");
        return respond(&mut client, "500 Internal Server Error", "{}");
    }

    // Wygeneruj własny JSON
    let json = match heatmap.to_json(days, levels) {
        Ok(json) => json,
        Err(e) => {
            eprintln!("Heatmap conversion error: {e}");
            return respond(&mut client, "500 Internal Server Error", "{}");
        }
    };

    Response::json(json).send(&mut client)
}

fn respond(client: &mut TcpStream, status: &str, body: &str) -> std::io::Result<()> {
    write!(
        client,
        "HTTP/1.1 {status}\r\n\
        Content-Type: application/json\r\n\
        Content-Length: {}\r\n\
        Connection: close\r\n\
        \r\n\
        {body}",
        body.len()
    )
}
