use std::fmt::{Display, Formatter};
use std::sync::PoisonError;

/// Кастомизированные ошибки
#[derive(Debug)]
pub enum CustomError {
    InvalidDateFormat(String),
    ParsingError(String),
    WriteChannelError(String),
    ReadChannelError(String),
    WrongTcpRequestFormat(String),
    WrongUdpAddress(String),
    UnknownKind(String),
    UnknownTicker(String),
    EmptyTickersList,
    MutexError(String),
    AnyError(std::io::Error),
    WriteTcpError,
    EmptyFileError(String),
}

impl Display for CustomError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDateFormat(error) => {
                write!(f, "Неверный формат даты '{}", error)
            }
            Self::ParsingError(error) => write!(f, "Ошибка парсинга {}", error),
            Self::WriteChannelError(text) => write!(f, "Ошибка записи в канал {}", text),
            Self::ReadChannelError(text) => write!(f, "Ошибка чтения {}", text),
            Self::WrongTcpRequestFormat(name) => write!(f, "Неверный формат записи {}", name),
            Self::UnknownKind(name) => write!(f, "Неизвестный тип операции {}", name),
            Self::WrongUdpAddress(text) => write!(f, "Невалидный upd адрес {}", text),
            Self::UnknownTicker(err) => write!(f, "Неизвестный тикер {}", err),
            Self::EmptyTickersList => write!(f, "Пустой список тикеров"),
            Self::MutexError(err) => {
                write!(f, "Ошибка захвата мьютекса {}", err)
            }
            Self::AnyError(err) => {
                write!(f, "{err}")
            }
            Self::WriteTcpError => write!(f, "Ошибка записи по tcp"),
            Self::EmptyFileError(error) => write!(f, "Пустой файл {}", error),
        }
    }
}

impl<T> From<PoisonError<T>> for CustomError {
    fn from(err: PoisonError<T>) -> Self {
        CustomError::MutexError(err.to_string())
    }
}

impl From<std::io::Error> for CustomError {
    fn from(err: std::io::Error) -> Self {
        CustomError::AnyError(err)
    }
}
impl std::error::Error for CustomError {}
