use crate::StockDictionary;
use crate::error::CustomError;
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StockQuote {
    pub ticket: String,
    pub price: f64,
    pub volume: u32,
    pub timestamp_ms: u64,
}

impl Display for StockQuote {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let p = format!("{:.2}", self.price);
        writeln!(
            f,
            "{}|{}|{}|{}",
            self.ticket, p, self.volume, self.timestamp_ms
        )
    }
}
impl StockQuote {
    pub fn new(ticket: String, price: f64, volume: u32) -> StockQuote {
        StockQuote {
            ticket,
            price,
            volume,
            timestamp_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("Time went backwards")
                .as_millis() as u64,
        }
    }

    /// Строка без завершающего `\n`.
    pub fn to_wire_line(&self) -> String {
        let p = format!("{:.2}", self.price);
        format!(
            "{}|{}|{}|{}",
            self.ticket, p, self.volume, self.timestamp_ms
        )
    }

    /// Разбор полезной нагрузки без `\n`.
    pub fn from_wire_line(line: &str, s_d: &StockDictionary) -> Result<Self, CustomError> {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() != 4 {
            Err(CustomError::ParsingError(format!(
                "Неверный формат строки котировки {}",
                line
            )))
        } else {
            let ticket = parts[0].trim();
            if !s_d.contains(ticket) {
                return Err(CustomError::ParsingError(format!(
                    "Тикет отсутствует в справочнике {}",
                    ticket
                )));
            }
            let price: f64 = parts[1].trim().parse::<f64>().map_err(|err| {
                CustomError::ParsingError(format!("Неверный формат цены котировки {}", err))
            })?;

            if price < 0.0 {
                return Err(CustomError::ParsingError(format!(
                    "Неверный формат цены котировки: цена не может быть отрицательной {}",
                    price
                )));
            }
            let volume: u32 = parts[2].trim().parse::<u32>().map_err(|err| {
                CustomError::ParsingError(format!("Неверный формат объема котировки {}", err))
            })?;

            let timestamp: u64 = parts[3].trim().parse::<u64>().map_err(|err| {
                CustomError::ParsingError(format!("Неверный формат времени котировки {}", err))
            })?;
            Ok(Self {
                ticket: ticket.to_string(),
                price,
                volume,
                timestamp_ms: timestamp,
            })
        }
    }
}
