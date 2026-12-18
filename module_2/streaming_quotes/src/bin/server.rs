use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;
use streaming_quotes::{Channels, Server, start_ticker};

fn main() {
    let channels = Channels::new(RwLock::new(HashMap::new()));
    let tx_ref = Arc::clone(&channels);
    let tx_ref2 = Arc::clone(&channels);
    let tx_ref3 = Arc::clone(&channels);

    thread::spawn(move || start_ticker(tx_ref));

    let server = match Server::new("127.0.0.1:7878", "127.0.0.1:7879") {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Error creating server: {:?}", err);
            return;
        }
    };

    let server_ref = Arc::new(server);
    let server_ref2 = Arc::clone(&server_ref);
    let server_ref3 = Arc::clone(&server_ref);

    thread::spawn(move || server_ref.serve_ping());
    thread::spawn(move || server_ref2.subscriptions_watcher(tx_ref3));

    server_ref3.serve_tcp(tx_ref2);
}
