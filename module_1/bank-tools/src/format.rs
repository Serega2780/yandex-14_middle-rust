use std::fmt::{Display, Formatter};
use std::str::FromStr;

/// Возможные форматы представления операций
#[derive(Debug, Clone)]
pub enum Format {
    Csv,
    Text,
    Bin,
}

impl FromStr for Format {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "csv" => Ok(Format::Csv),
            "text" => Ok(Format::Text),
            "bin" => Ok(Format::Bin),
            _ => Err(format!("Неизвестный формат операции: {}", s)),
        }
    }
}

impl Display for Format {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Csv => write!(f, "csv"),
            Self::Text => write!(f, "text"),
            Self::Bin => write!(f, "bin"),
        }
    }
}
