use std::{env, net::TcpListener};
mod config;
mod forgejo;

fn main() {
    let config = config::Config::build();
    let addr = format!("{}:{}", config.network.host, config.network.port);
    let listener = TcpListener::bind(addr).unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();

        println!("Connection established!");
    }
}
