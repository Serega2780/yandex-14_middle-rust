use crate::STOCKS;
use crate::quote::StockQuote;
use rand::random_range;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::mpsc::Sender;
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
pub struct Ticker {}

impl Ticker {
    pub fn new() -> Self {
        Self {}
    }

    pub fn generate_ticker(&self, channels: Arc<RwLock<HashMap<SocketAddr, Sender<StockQuote>>>>) {
        loop {
            thread::sleep(Duration::from_millis(random_range(100..501)));
            let strs = STOCKS
                .trim()
                .split(',')
                .map(|s| s.trim())
                .collect::<Vec<&str>>();
            let ticker = *strs.get(random_range(0..10)).expect("No ticker");
            let price = random_range(100.0..1000.0);
            let volume = match ticker {
                "AAPL" | "MSFT" | "TSLA" => random_range(1000..6000),
                _ => random_range(100..1100),
            };
            let sq = StockQuote::new(ticker.to_string(), price, volume);
            let mut channel_clone: Vec<Sender<StockQuote>> = Vec::new();
            match channels.read() {
                Ok(channels_vec) => channel_clone = channels_vec.values().cloned().collect(),
                Err(err) => eprintln!("Ошибка взятия read lock на каналы с котировками {}", err),
            }
            for tx in channel_clone.iter() {
                if let Err(err) = tx.send(sq.clone()) {
                    eprintln!("Ошибка рассылки котировок в каналы подписчиков {}", err);
                }
            }
        }
    }
}

impl Default for Ticker {
    fn default() -> Self {
        Self::new()
    }
}
