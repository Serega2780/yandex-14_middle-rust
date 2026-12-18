use crate::error::CustomError;
use crate::{STOCKS, Subscription};
use std::collections::HashSet;
use std::net::SocketAddr;

pub fn parse_tcp_request(tcp_request: &str) -> Result<Subscription, CustomError> {
    let trimmed_tcp_request = tcp_request.trim_start();
    if trimmed_tcp_request.is_empty() {
        return Err(CustomError::WrongTcpRequestFormat(
            "Пустой tcp-запрос".to_string(),
        ));
    }
    if !trimmed_tcp_request.starts_with("STREAM") {
        return Err(CustomError::WrongTcpRequestFormat(
            "Tcp-запрос должен начинаться с ключевого слова STREAM".to_string(),
        ));
    }
    let parts: Vec<&str> = trimmed_tcp_request.splitn(3, ' ').collect();
    if parts.len() != 3 {
        return Err(CustomError::WrongTcpRequestFormat("Tcp-запрос должен состоять из 3-х частей: STREAM <upd_address> <список tickets разделенных ','>".to_string()));
    }

    let command: &str = parts[0];
    if command != "STREAM" {
        return Err(CustomError::WrongTcpRequestFormat(
            format!("Неизвестная команда {}", command).to_string(),
        ));
    }

    let udp_address: SocketAddr = parts[1]
        .parse::<SocketAddr>()
        .map_err(|err| CustomError::WrongUdpAddress(err.to_string()))?;

    let tickets: HashSet<String> = parts[2]
        .split(',')
        .map(str::trim)
        .filter(|ticket| !ticket.is_empty())
        .map(|ticket| ticket.to_uppercase())
        .collect();

    if tickets.is_empty() {
        return Err(CustomError::EmptyTickersList);
    }
    validate_tickets(&tickets)?;
    Ok(Subscription::new(udp_address, tickets))
}

fn validate_tickets(tickets: &HashSet<String>) -> Result<(), CustomError> {
    for ticket in tickets {
        if !STOCKS.contains(ticket.as_str()) {
            return Err(CustomError::UnknownTicker(ticket.clone()));
        }
    }
    Ok(())
}
