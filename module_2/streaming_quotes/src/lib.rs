use crate::error::CustomError;
use crate::quote::StockQuote;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::process::exit;
use std::str::FromStr;
use std::sync::mpsc::Sender;
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{io, thread};

pub mod error;
pub mod protocol;
pub mod quote;
pub mod tickers;

const STOCKS: &str = include_str!("../assets/available_tickets.txt");

pub type Subscriptions = Arc<RwLock<HashMap<SocketAddr, Subscription>>>;
pub type Channels = Arc<RwLock<HashMap<SocketAddr, Sender<StockQuote>>>>;
#[derive(Debug, Eq, PartialEq, Clone)]
pub struct Subscription {
    pub udp_address: SocketAddr,
    pub tickets: HashSet<String>,
    pub updated_at: u64,
}

impl Subscription {
    pub fn new(udp_address: SocketAddr, tickets: HashSet<String>) -> Subscription {
        Subscription {
            udp_address,
            tickets,
            updated_at: get_current_timestamp(),
        }
    }
}

pub fn get_current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0) as u64
}

pub fn read_file(path: &str) -> Result<String, CustomError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let result = reader
        .lines()
        .map(|line| line.map(|s| s.trim().to_string()))
        .filter(|res| match res {
            Ok(s) => !s.is_empty(),
            Err(_) => true,
        })
        .collect::<io::Result<Vec<String>>>()?
        .join(",");
    if result.is_empty() {
        return Err(CustomError::EmptyFileError(path.to_string()));
    }
    Ok(result)
}

// Client
pub struct Client {
    pub socket: UdpSocket,
    udp_self_addr: String,
    tickets: String,
    stream: TcpStream,
}

impl Client {
    pub fn new(args: Vec<String>) -> Result<Self, CustomError> {
        let server_tcp: String = args[1].clone();
        let udp_self_addr = "127.0.0.1:".to_string() + &args[2];
        let tickets = read_file(&args[3])?;
        let socket = UdpSocket::bind(udp_self_addr.clone())?;
        let stream = TcpStream::connect(server_tcp.clone())?;

        Ok(Self {
            socket,
            udp_self_addr,
            tickets,
            stream,
        })
    }

    pub fn send_ping(&self, server_udp_address: SocketAddr) {
        loop {
            thread::sleep(Duration::from_millis(2_000));
            match &self.socket.send_to(b"PING\n", server_udp_address) {
                Ok(_) => {}
                Err(e) => eprintln!("PING send error {}", e),
            }
        }
    }

    pub fn send_command(&mut self) {
        match self
            .stream
            .write_all(format!("STREAM {} {}", self.udp_self_addr, self.tickets).as_bytes())
        {
            Ok(_) => (),
            Err(err) => {
                eprintln!("Error writing to tcp connection: {:?}", err);
                exit(1);
            }
        }
        match self.stream.write_all(b"\n") {
            Ok(_) => (),
            Err(err) => {
                eprintln!("Error writing to tcp connection: {:?}", err);
                exit(1);
            }
        }
        match self.stream.flush() {
            Ok(_) => (),
            Err(err) => {
                eprintln!("Error writing to tcp connection: {:?}", err);
                exit(1);
            }
        }
    }

    pub fn receive_response(&mut self) -> SocketAddr {
        let mut buf = [0u8; 1024];
        match self.stream.read(&mut buf) {
            Ok(size) => {
                let response = String::from_utf8_lossy(&buf[..size]).trim().to_string();
                if !response.starts_with("OK") {
                    eprintln!(
                        "Error getting response OK from tcp connection: {:?}",
                        response
                    );
                    exit(1);
                }
                eprintln!("{}", response);
                let r = response.split('|').collect::<Vec<&str>>();
                match SocketAddr::from_str(r[1].trim_end_matches(&['\n'][..])) {
                    Ok(addr) => addr,
                    Err(err) => {
                        eprintln!("Error parsing server socket address: {:?}", err);
                        exit(1);
                    }
                }
            }
            Err(err) => {
                eprintln!("Error getting response OK from tcp connection: {:?}", err);
                exit(1);
            }
        }
    }
}
