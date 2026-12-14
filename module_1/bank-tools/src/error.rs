use std::fmt::{Display, Formatter};
use std::num::ParseIntError;

/// Кастомизированные ошибки
#[derive(Debug)]
pub enum CustomError {
    InvalidDateFormat(String),
    FileError(String, String),
    WriteError(String),
    ReadError(String),
    WrongRecordFormat(String),
    WrongAmount(ParseIntError),
    UnknownKind(String),
    UnknownFormat(String),
    EmptyMandatoryFields(Vec<String>),
}

impl Display for CustomError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDateFormat(error) => {
                write!(f, "Неверный формат даты '{}", error)
            }
            Self::FileError(name, error) => {
                write!(f, "Ошибка при работе с файлом '{}' {}", name, error)
            }
            Self::WriteError(text) => write!(f, "Ошибка записи {}", text),
            Self::ReadError(text) => write!(f, "Ошибка чтения {}", text),
            Self::WrongRecordFormat(name) => write!(f, "Неверный формат записи {}", name),
            Self::UnknownKind(name) => write!(f, "Неизвестный тип операции {}", name),
            Self::WrongAmount(err) => write!(f, "Неизвестная сумма операции {}", err),
            Self::UnknownFormat(err) => write!(f, "Неизвестный формат {}", err),
            Self::EmptyMandatoryFields(err) => write!(f, "Обязательные поля пустые {:?}", *err),
        }
    }
}

impl std::error::Error for CustomError {}
