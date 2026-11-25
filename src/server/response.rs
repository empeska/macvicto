use std::io::{self, Write};

pub struct Response {
    pub status: u16,
    pub reason: &'static str,
    pub content_type: &'static str,
    pub body: String,
}

impl Response {
    pub fn new(
        status: u16,
        reason: &'static str,
        content_type: &'static str,
        body: String,
    ) -> Self {
        Self {
            status,
            reason,
            content_type,
            body,
        }
    }

    pub fn json(body: serde_json::Value) -> Self {
        Self::new(200, "OK", "application/json", body.to_string())
    }

    pub fn not_found() -> Self {
        Self::new(404, "Not Found", "application/json", "{}".to_string())
    }

    pub fn method_not_allowed() -> Self {
        Self::new(
            405,
            "Method Not Allowed",
            "application/json",
            "{}".to_string(),
        )
    }

    pub fn internal_server_error() -> Self {
        Self::new(
            500,
            "Internal Server Error",
            "application/json",
            "{}".to_string(),
        )
    }

    pub fn send(&self, stream: &mut impl Write) -> io::Result<()> {
        write!(
            stream,
            "HTTP/1.1 {} {}\r\n\
             Content-Type: {}\r\n\
             Content-Length: {}\r\n\
             Connection: close\r\n\
             \r\n",
            self.status,
            self.reason,
            self.content_type,
            self.body.len(),
        )?;

        stream.write_all(self.body.as_bytes())?;
        Ok(())
    }
}
