use std::env;
mod config;
mod forgejo;

fn main() {
    let args = env::vars();
    for i in args {
        println!("{} = {}", i.0, i.1);
    }
}
