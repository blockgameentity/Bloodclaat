//! An error in the shape of ureq's: a status with the answer, whose body is read from what is open, or a
//! failure on the way with its cause.
use std::error::Error as StdError;
use std::fmt;
use std::fs::File;
use std::io::{self, Read};

pub struct Stream {
    file: File,
    name: String,
}

impl fmt::Debug for Stream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Stream({})", self.name)
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        log::debug!("dropping stream: {:?}", self);
    }
}

pub struct Response {
    status: u16,
    text: String,
    reader: Box<dyn Read + Send + Sync>,
    stream: Stream,
    left: u64,
}

impl Response {
    pub fn open(status: u16, text: &str, left: u64) -> io::Result<Response> {
        let stream = Stream { file: File::open("/dev/zero")?, name: text.to_string() };
        Ok(Response { status, text: text.to_string(), reader: Box::new(File::open("/dev/zero")?), stream, left })
    }
    pub fn size(mut self) -> io::Result<usize> {
        let mut all = vec![1; self.left as usize];
        self.reader.read_exact(&mut all)?;
        self.stream.file.read_exact(&mut all[1..])?;
        Ok(all.iter().filter(|b| **b == 0).count())
    }
}

impl fmt::Debug for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Response[status: {}, status_text: {}]", self.status, self.text)
    }
}

#[derive(Debug)]
pub struct Transport {
    pub message: Option<String>,
    pub source: Option<Box<dyn StdError + Send + Sync>>,
}

#[derive(Debug)]
pub enum Error {
    Status(u16, Response),
    Transport(Transport),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Status(status, response) => write!(f, "status code {status} {}", response.text),
            Error::Transport(t) => write!(f, "transport: {}", t.message.as_deref().unwrap_or("none")),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::Transport(t) => t.source.as_ref().map(|s| &**s as &(dyn StdError + 'static)),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Refused(pub u32);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "refused {}", self.0)
    }
}

impl StdError for Refused {}

pub fn get(status: u16) -> Result<Response, Error> {
    if status == 0 {
        return Err(Error::Transport(Transport { message: Some("no route".to_string()), source: Some(Box::new(Refused(7))) }));
    }
    let response = Response::open(status, "of the test", 5000).map_err(|_| Error::Transport(Transport { message: None, source: None }))?;
    if status >= 400 { Err(Error::Status(status, response)) } else { Ok(response) }
}
