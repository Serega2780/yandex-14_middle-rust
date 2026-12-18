use crate::error::CustomError;
use crate::quote::StockQuote;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::fs::File;
use std::io;
use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::mpsc::Sender;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

pub mod error;
pub mod protocol;
pub mod quote;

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

// Server
pub struct Server {
    listener: TcpListener,
    udp_address: String,
    socket: UdpSocket,
    subscriptions: Subscriptions,
}

impl Server {
    pub fn new(tcp_addr: &str, udp_addr: &str) -> Result<Self, CustomError> {
        let udp_socket = UdpSocket::bind(udp_addr)?;
        println!("UDP server listening on {}", udp_addr);
        let listener = TcpListener::bind(tcp_addr)?;
        eprintln!("TCP server listening on {}", tcp_addr);
        Ok(Self {
            listener,
            udp_address: udp_addr.to_string(),
            socket: udp_socket,
            subscriptions: Arc::new(RwLock::new(HashMap::new())),
        })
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
}
