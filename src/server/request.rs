use std::{
    collections::HashMap,
    io::{self, Read},
};

pub struct Request {
    pub method: String,
    pub path: String,
    pub query: HashMap<String, String>,
}

impl Request {
    pub fn from_stream(stream: &mut impl Read) -> io::Result<Self> {
        let mut buffer = [0; 4096];
        let bytes_read = stream.read(&mut buffer)?;

        let request = String::from_utf8_lossy(&buffer[..bytes_read]);
        let request_line = request.lines().next().unwrap_or("");

        let mut parts = request_line.split_whitespace();

        let method = parts.next().unwrap_or("").to_string();
        let target = parts.next().unwrap_or("");

        if method.is_empty() || target.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid HTTP request",
            ));
        }

        let (path, query_string) = target.split_once('?').unwrap_or((target, ""));

        let query = query_string
            .split('&')
            .filter_map(|param| param.split_once('='))
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();

        Ok(Self {
            method,
            path: path.to_string(),
            query,
        })
    }

    pub fn query_param(&self, key: &str) -> Option<&str> {
        self.query.get(key).map(String::as_str)
    }
}
