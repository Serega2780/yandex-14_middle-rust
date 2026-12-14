use std::fmt::{Display, Formatter};
use std::str::FromStr;

/// Типы операций
#[derive(Debug, PartialEq)]
pub enum Kind {
    Income,
    Expense,
}

impl FromStr for Kind {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "income" => Ok(Kind::Income),
            "expense" => Ok(Kind::Expense),
            _ => Err(format!("Неизвестный тип операции: {}", s)),
        }
    }
}

impl Display for Kind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Income => write!(f, "income"),
            Self::Expense => write!(f, "expense"),
        }
    }
}

/// Структура, описывающая операцию
#[derive(Debug)]
pub struct Operation {
    pub date: String,
    pub category: String,
    pub kind: Kind,
    pub amount: i64,
}

/// Структура для хранения промежуточных результатов действий, реализующих Transaction
pub struct Metadata {
    pub ops: Vec<Operation>,
    pub ops2: Vec<Operation>,
    pub result: String,
}

impl Metadata {
    pub fn new() -> Self {
        Self {
            ops: vec![],
            ops2: vec![],
            result: String::new(),
        }
    }
}

impl Default for Metadata {
    fn default() -> Self {
        Self::new()
    }
}

impl Operation {
    pub fn new(date: String, category: String, kind: Kind, amount: i64) -> Self {
        Operation {
            date,
            category,
            kind,
            amount,
        }
    }
}
