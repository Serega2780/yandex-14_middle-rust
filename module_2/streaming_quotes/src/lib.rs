use crate::error::CustomError;
use crate::protocol::parse_tcp_request;
use crate::quote::StockQuote;
use crate::tickers::Ticker;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::iter::Iterator;
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::process::exit;
use std::str::FromStr;
use std::string::ToString;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, RwLock, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{io, thread};

pub mod error;
pub mod protocol;
pub mod quote;
pub mod tickers;

pub type StockDictionary = HashSet<String>;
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
    pub stocks_dictionary: StockDictionary,
    ticker_tx_channel: Sender<Vec<SocketAddr>>,
}

impl Server {
    pub fn new(
        tcp_addr: &str,
        udp_addr: &str,
        ticker_tx_channel: Sender<Vec<SocketAddr>>,
    ) -> Result<Self, CustomError> {
        let udp_socket = UdpSocket::bind(udp_addr)?;
        println!("UDP server listening on {}", udp_addr);
        let listener = TcpListener::bind(tcp_addr)?;
        eprintln!("TCP server listening on {}", tcp_addr);
        Ok(Self {
            listener,
            udp_address: udp_addr.to_string(),
            socket: udp_socket,
            subscriptions: Arc::new(RwLock::new(HashMap::new())),
            stocks_dictionary: new_stocks_dictionary(),
            ticker_tx_channel,
        })
    }

    pub fn serve_tcp(&self, tx_ref: Channels) {
        eprintln!("Start serving tcp...");
        for stream in self.listener.incoming() {
            match stream {
                Ok(mut stream) => {
                    let cs = Arc::clone(&self.subscriptions);
                    let cs2 = Arc::clone(&self.subscriptions);
                    let tx_ref = Arc::clone(&tx_ref);
                    let s_d = self.stocks_dictionary.clone();
                    let server_socket = match self.socket.try_clone() {
                        Ok(s) => s,
                        Err(err) => {
                            eprintln!("UDP socket clone error {}", err);
                            continue;
                        }
                    };
                    let udp_address = self.udp_address.clone();
                    thread::spawn(move || {
                        let reader = BufReader::new(&stream);
                        match add_client(reader, cs, s_d) {
                            Ok(sa) => {
                                write_flush_wrapper(&mut stream, udp_address);
                                drop(stream);
                                thread::spawn(move || {
                                    start_ticker_listener(sa, server_socket, tx_ref, cs2);
                                });
                            }
                            Err(err) => match err {
                                CustomError::WrongTcpRequestFormat(_) => {
                                    write_error_response(&mut stream, b"ERR invalid command\n", err)
                                }
                                CustomError::WrongUdpAddress(_) => write_error_response(
                                    &mut stream,
                                    b"ERR invalid udp address\n",
                                    err,
                                ),
                                CustomError::EmptyTickersList => write_error_response(
                                    &mut stream,
                                    b"ERR empty ticker list\n",
                                    err,
                                ),
                                CustomError::UnknownTicker(_) => {
                                    write_error_response(&mut stream, b"ERR unknown ticker\n", err)
                                }
                                _ => write_error_response(&mut stream, b"Other error\n", err),
                            },
                        }
                    });
                }
                Err(e) => eprintln!("Connection failed: {}", e),
            }
        }
    }

    pub fn serve_ping(&self) {
        eprintln!("Start serving ping...");
        let server_socket = match self.socket.try_clone() {
            Ok(s) => s,
            Err(err) => {
                eprintln!("Ошибка клонирования udp socker сервера {}", err);
                return;
            }
        };
        let mut buf = [0u8; 1024];
        loop {
            match server_socket.recv_from(&mut buf) {
                Ok((usize, socket_addr)) => {
                    let received: String =
                        String::from_utf8_lossy(&buf[..usize]).trim().to_string();
                    if "PING".eq_ignore_ascii_case(&received) {
                        if let Ok(mut subs) = self.subscriptions.write() {
                            if let Some(sub) = subs.get_mut(&socket_addr) {
                                sub.updated_at = get_current_timestamp();
                            } else {
                                eprintln!("Не найдена подписка для {}", socket_addr);
                            }
                        } else {
                            eprintln!("Ошибка write lock для {}", socket_addr);
                        }
                    } else {
                        eprintln!("Неизвестная команда {} для {}", received, socket_addr);
                    }
                }
                Err(err) => {
                    eprintln!("Ошибка чтения udp сокета {}", err);
                    return;
                }
            }
        }
    }

    pub fn subscriptions_watcher(&self) {
        loop {
            thread::sleep(Duration::from_millis(2_000));
            {
                match self.subscriptions.write() {
                    Ok(mut guard_write) => {
                        let temp = guard_write
                            .values()
                            .filter(|&s| s.updated_at.abs_diff(get_current_timestamp()) > 5_000)
                            .map(|s| s.udp_address)
                            .collect::<Vec<SocketAddr>>();
                        guard_write.retain(|&s_a, _s| !temp.contains(&s_a));
                        match self.ticker_tx_channel.send(temp) {
                            Ok(_) => {}
                            Err(err) => eprintln!(
                                "Ошибка отправки списка сокетов на удаление из рассылки {}",
                                err
                            ),
                        }
                    }
                    Err(err) => {
                        eprintln!("Ошибка получения write lock subscriptions {}", err)
                    }
                }
            }
        }
    }
}
pub fn get_current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0) as u64
}

pub fn start_ticker(
    tx_ref: Channels,
    s_d: HashSet<String>,
    ticker_rx_channel: Receiver<Vec<SocketAddr>>,
) {
    Ticker::new().generate_ticker(tx_ref, s_d, ticker_rx_channel)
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

fn new_stocks_dictionary() -> StockDictionary {
    include_str!("../assets/available_tickets.txt")
        .trim()
        .split(',')
        .map(str::trim)
        .filter(|ticker| !ticker.is_empty())
        .map(str::to_string)
        .collect()
}
fn add_client(
    reader: BufReader<&TcpStream>,
    subscriptions: Subscriptions,
    s_d: StockDictionary,
) -> Result<SocketAddr, CustomError> {
    fn save_subscription(
        subscription: Subscription,
        subscriptions: Subscriptions,
    ) -> Result<SocketAddr, CustomError> {
        let lock_write = subscriptions.write();
        match lock_write {
            Ok(mut s) => {
                let result = subscription.udp_address;
                (*s).insert(subscription.udp_address, subscription);
                Ok(result)
            }
            Err(err) => Err(CustomError::from(err)),
        }
    }
    fn read_line(mut reader: BufReader<&TcpStream>) -> Result<String, CustomError> {
        let mut tcp_request = String::new();
        match reader.read_line(&mut tcp_request) {
            Ok(_) => {
                println!("{}", tcp_request);
                Ok(tcp_request)
            }
            Err(err) => Err(CustomError::from(err)),
        }
    }

    let tcp_request = read_line(reader)?;
    let subscription = parse_tcp_request(tcp_request.as_str(), s_d)?;
    save_subscription(subscription, subscriptions)
}

fn write_error_response(writer: &mut TcpStream, message: &[u8], err: CustomError) {
    writer
        .write_all(message)
        .expect("Could not write to stream");
    writer.flush().expect("Could not flush stream");
    eprintln!("Connection failed: {}", err)
}

fn write_flush_wrapper(writer: &mut TcpStream, udp_address: String) {
    match writer.write_all(format!("OK|{}\n", udp_address).as_bytes()) {
        Ok(_) => (),
        Err(err) => eprintln!("Could not write to stream: {}", err),
    }
    match writer.flush() {
        Ok(_) => (),
        Err(err) => eprintln!("Could not write to stream: {}", err),
    }
}

fn start_ticker_listener(
    sa: SocketAddr,
    socket: UdpSocket,
    tx_ref: Channels,
    subscriptions_ref: Subscriptions,
) {
    let (ticker_tx, ticker_rx) = mpsc::channel();
    match tx_ref.write() {
        Ok(mut guard) => {
            guard.insert(sa, ticker_tx);
        }
        Err(err) => {
            eprintln!(
                "Ошибка добавления канала для записи котировок для {} {}",
                sa, err
            );
            return;
        }
    }
    loop {
        match ticker_rx.recv() {
            Ok(stock_quote) => match subscriptions_ref.read() {
                Ok(hm) => {
                    let subs = hm.get(&sa);
                    if let Some(subs) = subs
                        && is_contains_ticket(subs, &stock_quote.ticket)
                        && let Err(err) = socket.send_to(stock_quote.to_wire_line().as_bytes(), sa)
                    {
                        eprintln!("Ошибка отправки котировки для {} {}", sa, err);
                    }
                }
                Err(err) => {
                    eprintln!("Ошибка получения read_lock на Subcriptions {}", err);
                    continue;
                }
            },
            Err(err) => {
                eprintln!("Канал котировок закрыт для {}. Завершаем поток {}", sa, err);
                break;
            }
        }
    }
}

fn is_contains_ticket(subs: &Subscription, ticket: &String) -> bool {
    subs.tickets.contains(ticket)
}

// Client
pub struct Client {
    pub socket: UdpSocket,
    udp_self_addr: String,
    tickets: String,
    stream: TcpStream,
    pub stocks_dictionary: StockDictionary,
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
            stocks_dictionary: new_stocks_dictionary(),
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
        let mut response = String::new();
        let mut reader = BufReader::new(&mut self.stream);
        match reader.read_line(&mut response) {
            Ok(_size) => {
                if !response.starts_with("OK") {
                    eprintln!(
                        "Error getting response OK from tcp connection: {:?}",
                        response
                    );
                    exit(1);
                }
                eprintln!("{}", response);
                let r = response.split('|').collect::<Vec<&str>>();
                if r.len() == 2 {
                    match SocketAddr::from_str(r[1].trim_end_matches(&['\n'][..])) {
                        Ok(addr) => addr,
                        Err(err) => {
                            eprintln!("Error parsing server udp address: {:?}", err);
                            exit(1);
                        }
                    }
                } else {
                    eprintln!("No udp server address received!");
                    exit(1);
                }
            }
            Err(err) => {
                eprintln!("Error getting response OK from tcp connection: {:?}", err);
                exit(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_quote_serde_ok() {
        let s_d = new_stocks_dictionary();
        let quote = StockQuote::new("TSLA".to_string(), 686.92, 1839);
        let quote_str = quote.to_wire_line();
        assert!(quote_str.contains("TSLA|686.92|1839"),);
        let quote2 = StockQuote::from_wire_line(&quote_str, &s_d).unwrap();
        assert_eq!(quote, quote2);
    }

    #[test]
    fn test_quote_serde_nok() {
        let s_d = new_stocks_dictionary();
        let quote_str_wrong = "TSLA2|686.92|1839|2346347657";
        assert!(matches!(
            StockQuote::from_wire_line(&quote_str_wrong, &s_d).unwrap_err(),
            CustomError::ParsingError(_)
        ));
    }

    #[test]
    fn test_quote_serde_nok2() {
        let s_d = new_stocks_dictionary();
        let quote_str_wrong = "TSLA|-686.92|1839|2346347657";
        assert!(matches!(
            StockQuote::from_wire_line(&quote_str_wrong, &s_d).unwrap_err(),
            CustomError::ParsingError(_)
        ));
    }

    #[test]
    fn test_quote_serde_nok3() {
        let s_d = new_stocks_dictionary();
        let quote_str_wrong = "TSLA|686.92|-1839|2346347657";
        assert!(matches!(
            StockQuote::from_wire_line(&quote_str_wrong, &s_d).unwrap_err(),
            CustomError::ParsingError(_)
        ));
    }

    #[test]
    fn test_stream_de_ok() {
        let s_d = new_stocks_dictionary();
        let stream_str = "STREAM 127.0.0.1:9000 AAPL,MSFT,GOOGL,TSLA,JPM";
        assert!(parse_tcp_request(stream_str, s_d).is_ok());
    }

    #[test]
    fn test_stream_de_nok() {
        let s_d = new_stocks_dictionary();
        let stream_str = "STREAMER 127.0.0.1:9000 AAPL,MSFT,GOOGL,TSLA,JPM";
        assert!(matches!(
            parse_tcp_request(stream_str, s_d).unwrap_err(),
            CustomError::WrongTcpRequestFormat(_),
        ));
    }

    #[test]
    fn test_stream_de_nok2() {
        let s_d = new_stocks_dictionary();
        let stream_str = "STREAM 555.555.555.555:9000 AAPL,MSFT,GOOGL,TSLA,JPM";
        assert!(matches!(
            parse_tcp_request(stream_str, s_d).unwrap_err(),
            CustomError::WrongUdpAddress(_),
        ));
    }

    #[test]
    fn test_stream_de_nok3() {
        let s_d = new_stocks_dictionary();
        let stream_str = "STREAM 255.255.255.255:9000 ";
        assert!(matches!(
            parse_tcp_request(stream_str, s_d).unwrap_err(),
            CustomError::EmptyTickersList,
        ));
    }

    #[test]
    fn test_stream_de_nok4() {
        let s_d = new_stocks_dictionary();
        let stream_str = "STREAM 127.0.0.1:9000 AAPL5,MSFT,GOOGL,TSLA,JPM";
        assert!(matches!(
            parse_tcp_request(stream_str, s_d).unwrap_err(),
            CustomError::UnknownTicker(_),
        ));
    }

    #[test]
    fn test_read_file_ok() {
        let file_path = "tickets.txt";
        let ops: Vec<String> = vec![
            "AAPL".to_string(),
            "\n\n".to_string(),
            "  MSFT  ".to_string(),
            "\n".to_string(),
            "GOOGL ".to_string(),
            " TSLA".to_string(),
            "\n\n\n".to_string(),
            "JPM".to_string(),
        ];
        create_test_file(file_path, &ops);
        assert!(read_file(file_path).is_ok());
        fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_read_file_nok() {
        let file_path = "tickets2.txt";
        let ops: Vec<String> = vec![];
        create_test_file(file_path, &ops);
        assert!(matches!(
            read_file(file_path).unwrap_err(),
            CustomError::EmptyFileError(_)
        ));
        fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_read_file_nok2() {
        let file_path = "tickets3.txt";
        assert!(matches!(
            read_file(file_path).unwrap_err(),
            CustomError::AnyError(_)
        ));
    }

    #[test]
    fn test_tickets_filter_ok() {
        let ticket = "AAPL".to_string();
        let subscrition: Subscription = Subscription::new(
            SocketAddr::from_str("127.0.0.1:2323").unwrap(),
            HashSet::from(["AAPL".to_string(), "MSFT".to_string(), "TSLA".to_string()]),
        );
        assert_eq!(true, is_contains_ticket(&subscrition, &ticket))
    }

    #[test]
    fn test_tickets_filter_nok() {
        let ticket = "AAPL".to_string();
        let subscrition: Subscription = Subscription::new(
            SocketAddr::from_str("127.0.0.1:2323").unwrap(),
            HashSet::from(["MSFT".to_string(), "TSLA".to_string()]),
        );
        assert_eq!(false, is_contains_ticket(&subscrition, &ticket))
    }

    fn create_test_file(path: &str, ops: &Vec<String>) {
        let mut f = File::create(path).unwrap();
        for op in ops.iter() {
            f.write(op.as_bytes()).unwrap();
        }
        f.flush().unwrap();
    }
}
