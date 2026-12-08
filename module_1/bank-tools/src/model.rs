use std::fmt::{Display, Formatter};
use std::str::FromStr;

/// Категории операций
#[derive(Debug, PartialEq)]
pub enum Category {
    Salary,
    Rent,
}

impl Display for Category {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Salary => write!(f, "salary"),
            Self::Rent => write!(f, "rent"),
        }
    }
}

impl FromStr for Category {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "salary" => Ok(Category::Salary),
            "rent" => Ok(Category::Rent),
            _ => Err(format!("Неизвестная категория операции: {}", s)),
        }
    }
}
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
    pub category: Category,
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

impl Operation {
    pub fn new(date: String, category: Category, kind: Kind, amount: i64) -> Self {
        Operation {
            date,
            category,
            kind,
            amount,
        }
    }
}
