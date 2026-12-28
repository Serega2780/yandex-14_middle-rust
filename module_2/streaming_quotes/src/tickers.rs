use crate::quote::StockQuote;
use crate::{Channels, StockDictionary};
use rand::random_range;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;

#[derive(Debug)]
pub struct Ticker {}

impl Ticker {
    pub fn new() -> Self {
        Self {}
    }

    pub fn generate_ticker(
        &self,
        channels: Channels,
        s_d: StockDictionary,
        ticker_rx_channel: Receiver<Vec<SocketAddr>>,
    ) {
        let channels_for_remove = Arc::clone(&channels);
        thread::spawn(move || {
            while let Ok(to_remove) = ticker_rx_channel.recv() {
                match channels_for_remove.write() {
                    Ok(mut guard) => {
                        for addr in to_remove {
                            if let Some(s) = guard.remove(&addr) {
                                drop(s);
                            }
                        }
                    }
                    Err(err) => {
                        eprintln!("channels write lock error: {}", err);
                        break;
                    }
                }
            }
            eprintln!("remove worker stopped: ticker_rx_channel closed");
        });
        let stocks: Vec<String> = s_d.into_iter().collect();
        loop {
            thread::sleep(Duration::from_millis(random_range(100..501)));
            let ticker = stocks
                .get(random_range(0..stocks.len()))
                .expect("No ticker")
                .clone();
            let price = random_range(100.0..1000.0);
            let volume = match ticker.as_str() {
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
