use std::net::SocketAddr;
use std::process::exit;
use std::sync::Arc;
use std::{env, thread};
use streaming_quotes::Client;
use streaming_quotes::quote::StockQuote;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 {
        eprintln!(
            "Неверное число аргументов! Пример запуска:  client 127.0.0.1:7878 9000 client_tickets.txt"
        );
        exit(1);
    }

    let mut client = match Client::new(args) {
        Ok(client) => client,
        Err(err) => {
            eprintln!("Error creating client: {:?}", err);
            exit(1);
        }
    };

    client.send_command();
    let server_udp_address: SocketAddr = client.receive_response();

    let client_ref = Arc::new(client);
    let client_ref2 = Arc::clone(&client_ref);

    thread::spawn(move || client_ref.send_ping(server_udp_address));

    let mut buf = [0u8; 1024];
    loop {
        if let Ok((size, _socket_addr)) = client_ref2.socket.recv_from(&mut buf) {
            let quote_result = match str::from_utf8(&buf[..size]) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("UTF-8 validation failed: {}", e);
                    continue;
                }
            };
            match StockQuote::from_wire_line(quote_result, &client_ref2.stocks_dictionary) {
                Ok(quote) => println!("{}", quote),
                Err(err) => {
                    eprintln!("StockQuote deserialization error: {:?}", err);
                }
            }
        }
    }
}
