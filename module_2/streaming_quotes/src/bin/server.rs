use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock, mpsc};
use std::thread;
use streaming_quotes::{Channels, Server, start_ticker};

fn main() {
    let channels = Channels::new(RwLock::new(HashMap::new()));
    let tx_ref = Arc::clone(&channels);
    let tx_ref2 = Arc::clone(&channels);

    let (ticker_tx_channel, ticker_rx_channel) = mpsc::channel::<Vec<SocketAddr>>();

    let server = match Server::new("127.0.0.1:7878", "127.0.0.1:7879", ticker_tx_channel) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Error creating server: {:?}", err);
            return;
        }
    };
    let set = server.stocks_dictionary.clone();
    thread::spawn(move || start_ticker(tx_ref, set, ticker_rx_channel));

    let server_ref = Arc::new(server);
    let server_ref2 = Arc::clone(&server_ref);
    let server_ref3 = Arc::clone(&server_ref);

    thread::spawn(move || server_ref.serve_ping());
    thread::spawn(move || server_ref2.subscriptions_watcher());

    server_ref3.serve_tcp(tx_ref2);
}
