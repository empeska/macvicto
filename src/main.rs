mod config;
mod forgejo;
mod server;

use config::Config;
use server::Server;

fn main() {
    let config = Config::build();
    let server = Server::new(&config);
    server.run();
}
