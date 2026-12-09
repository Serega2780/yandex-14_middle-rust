use crate::bin_format::MAGIC_BYTES;
use crate::error::CustomError;
use crate::format::Format;
use crate::model::{Metadata, Operation};
use chrono::NaiveDate;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, Write, stdin};
use tools_macros::Transaction;

pub mod bin_format;
pub mod csv_format;
pub mod error;
pub mod format;
pub mod model;
pub mod text_format;

#[macro_export]
macro_rules! tx_chain {
    ( $first:expr $(, $rest:expr )* $(,)? ) => {{
        let tx = $first;
        $(
            let tx = $crate::TxCombinator { t1: tx, t2: $rest };
        )*
        tx
    }};
}

trait ReadSeek: Read + Seek {}
impl<T: Read + Seek> ReadSeek for T {}

/// Общий трейт, реализуемый различными операциями - чтение, сравнение, запись ...
pub trait Transaction {
    fn apply(&mut self, storage: &mut Metadata) -> Result<(), CustomError>;
}

/// Структура для объединения операций, реализующих Transaction
pub struct TxCombinator<T1: Transaction, T2: Transaction> {
    pub t1: T1,
    pub t2: T2,
}

impl<T1: Transaction, T2: Transaction> Transaction for TxCombinator<T1, T2> {
    fn apply(&mut self, storage: &mut Metadata) -> Result<(), CustomError> {
        self.t1.apply(storage)?;
        self.t2.apply(storage)?;
        Ok(())
    }
}

/// Структура для чтения источника (Read) с определенным форматом - csv, text, bin
#[derive(Transaction)]
#[transaction("readsource")]
pub struct ReadSource<'a> {
    pub format_from: Format,
    pub input: &'a mut dyn Read,
}

impl<'a> ReadSource<'a> {
    pub fn new(format: Format, input: &'a mut dyn Read) -> Self {
        Self {
            format_from: format,
            input,
        }
    }
}
/// Структура для записи в получатель (Write) с определенным форматом - csv, text, bin
#[derive(Transaction)]
#[transaction("writesource")]
pub struct WriteSource<'a> {
    pub format_to: Format,
    pub output: &'a mut dyn Write,
}

impl<'a> WriteSource<'a> {
    pub fn new(format: Format, output: &'a mut dyn Write) -> Self {
        Self {
            format_to: format,
            output,
        }
    }
}

/// Структура для чтения файла по пути path
#[derive(Transaction)]
#[transaction("readpath")]
pub struct ReadPath {
    path: String,
}

impl ReadPath {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
        }
    }
}

/// Структура для сравнения списков транзакций, полученных из разных файлов
#[derive(Transaction)]
#[transaction("compare")]
pub struct Compare {}

/// Функция, которая возвращает Read на файл, если присутствует аргумент командной строки с именем файла
/// и std::io::Stdin в противном случае
pub fn get_input(args: &Vec<&str>) -> Result<Box<dyn Read>, CustomError> {
    if args.len() >= 4 {
        match open_file(args[3]) {
            Ok(f) => Ok(Box::new(f)),
            Err(e) => Err(CustomError::FileError(args[3].to_string(), e.to_string())),
        }
    } else {
        println!("Введите строки вида: 2026-04-02,rent,expense,40000 <Enter>");
        println!("Окончание ввода: <Enter> пустой строки");
        Ok(Box::new(stdin()))
    }
}

/// Функция проверки валидного формата даты
pub fn is_valid_date(date: &str) -> Result<(), CustomError> {
    (date.len() == 10 && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok())
        .then_some(())
        .ok_or(CustomError::InvalidDateFormat(date.to_string()))
}

fn write_operations<R: Write>(
    writer: &mut R,
    format_to: &Format,
    ops: &[Operation],
) -> Result<(), CustomError> {
    match format_to {
        Format::Csv => csv_format::write_operations(writer, ops),
        Format::Text => text_format::write_operations(writer, ops),
        Format::Bin => bin_format::write_operations(writer, ops),
    }
}
fn read_operations<R: Read>(
    reader: &mut R,
    format_from: &Format,
) -> Result<Vec<Operation>, CustomError> {
    match format_from {
        Format::Csv => csv_format::read_operations(reader),
        Format::Text => text_format::read_operations(reader),
        Format::Bin => bin_format::read_operations(reader),
    }
}

fn open_file(path: &str) -> Result<Box<dyn Read>, CustomError> {
    match File::open(path) {
        Ok(f) => Ok(Box::new(f)),
        Err(e) => Err(CustomError::FileError(path.to_owned(), format!("{}", e))),
    }
}
fn compare_operation(op: &Operation, op2: &Operation, pos: &i32) -> String {
    if !op.date.eq(&op2.date) {
        return format!(
            "Транзакции отличаются на позиции {}: date: {} != {}",
            pos, &op.date, &op2.date
        );
    } else if op.category != (op2.category) {
        return format!(
            "Транзакции отличаются на позиции {}: category: {} != {}",
            pos, &op.category, &op2.category
        );
    } else if op.kind != (op2.kind) {
        return format!(
            "Транзакции отличаются на позиции {}: kind: {} != {}",
            pos, &op.kind, &op2.kind
        );
    } else if op.amount != (op2.amount) {
        return format!(
            "Транзакции отличаются на позиции {}: amount: {} != {}",
            pos, &op.amount, &op2.amount
        );
    }
    String::from("OK")
}

fn open_file_seek(path: &str) -> Result<Box<dyn ReadSeek>, CustomError> {
    match File::open(path) {
        Ok(f) => Ok(Box::new(f)),
        Err(e) => Err(CustomError::FileError(path.to_owned(), format!("{}", e))),
    }
}

fn read_operations_file(path: &str) -> Result<Vec<Operation>, CustomError> {
    let mut reader = open_file_seek(path)?;
    let format = get_format_from_source(&mut reader)?;
    read_operations(&mut reader, &format)
}

fn get_format_from_source<R: ReadSeek>(reader: &mut R) -> Result<Format, CustomError> {
    let mut buf_reader = BufReader::new(reader);
    let mut input = String::new();
    match buf_reader.read_line(&mut input) {
        Ok(s) => {
            if s == 0 {
                return Err(CustomError::WrongRecordFormat(
                    "Пустой источник".to_string(),
                ));
            }
            let result = match input.as_bytes().starts_with(MAGIC_BYTES) {
                true => Ok(Format::Bin), // первая строка = 5 байт (количество операций (4 байта) и \n => бинарный формат)
                _ => {
                    let parts: Vec<&str> = input.as_str().trim().split(',').collect();
                    if parts.len() == 4 {
                        Ok(Format::Csv)
                    } else if input.as_str().trim().split(';').collect::<Vec<_>>().len() == 4 {
                        Ok(Format::Text)
                    } else {
                        Err(CustomError::WrongRecordFormat(input.to_owned()))
                    }
                }
            };
            buf_reader
                .rewind()
                .map_err(|e| CustomError::FileError(input.to_owned(), format!("{}", e)))?;
            result
        }
        Err(e) => Err(CustomError::FileError(input.clone(), format!("{}", e))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Format;
    use crate::model::{Kind, Metadata, Operation};
    use crate::{Transaction, bin_format, csv_format, text_format};
    use std::fs;
    use std::fs::File;
    use std::io::Cursor;

    #[test]
    fn test_compare_operations_ok() {
        let ops = vec![
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
            Operation::new(
                "2026-04-02".to_string(),
                "rent".to_string(),
                Kind::Expense,
                40000,
            ),
        ];
        let path1 = "test_compare_ok.csv";
        let path2 = "test_compare_ok.txt";
        create_test_file(path1, &Format::Csv, &ops);
        create_test_file(path2, &Format::Text, &ops);
        let mut metadata = Metadata::new();
        let read_path = ReadPath::new(path1);
        let read_path2 = ReadPath::new(path2);
        let compare = Compare {};
        let mut tx = tx_chain!(read_path, read_path2, compare);
        let result = tx.apply(&mut metadata);
        assert!(result.is_ok());

        fs::remove_file(path1).unwrap();
        fs::remove_file(path2).unwrap();
    }

    #[test]
    fn test_compare_operations_ok2() {
        let ops = vec![
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
            Operation::new(
                "2026-04-02".to_string(),
                "rent".to_string(),
                Kind::Expense,
                40000,
            ),
        ];
        let path1 = "test_compare_ok2.csv";
        let path2 = "test_compare_ok2.bin";
        create_test_file(path1, &Format::Csv, &ops);
        create_test_file(path2, &Format::Bin, &ops);
        let mut metadata = Metadata::new();
        let read_path = ReadPath::new(path1);
        let read_path2 = ReadPath::new(path2);
        let compare = Compare {};
        let mut tx = tx_chain!(read_path, read_path2, compare);
        let result = tx.apply(&mut metadata);
        assert!(result.is_ok());

        fs::remove_file(path1).unwrap();
        fs::remove_file(path2).unwrap();
    }

    #[test]
    fn test_compare_operations_diff_order() {
        let ops = vec![
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
            Operation::new(
                "2026-04-02".to_string(),
                "rent".to_string(),
                Kind::Expense,
                40000,
            ),
        ];
        let ops2 = vec![
            Operation::new(
                "2026-04-02".to_string(),
                "rent".to_string(),
                Kind::Expense,
                40000,
            ),
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
        ];
        let path1 = "test_compare_diff_order.csv";
        let path2 = "test_compare_diff_order.txt";
        create_test_file(path1, &Format::Csv, &ops);
        create_test_file(path2, &Format::Text, &ops2);
        let mut metadata = Metadata::new();
        let read_path = ReadPath::new(path1);
        let read_path2 = ReadPath::new(path2);
        let compare = Compare {};
        let mut tx = tx_chain!(read_path, read_path2, compare);
        let _result = tx.apply(&mut metadata);
        assert_eq!(
            metadata.result,
            "Транзакции отличаются на позиции 1: date: 2026-04-01 != 2026-04-02"
        );

        fs::remove_file(path1).unwrap();
        fs::remove_file(path2).unwrap();
    }

    #[test]
    fn test_compare_operations_diff_len() {
        let ops = vec![
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
            Operation::new(
                "2026-04-02".to_string(),
                "rent".to_string(),
                Kind::Expense,
                40000,
            ),
        ];
        let ops2 = vec![
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
            Operation::new(
                "2026-04-02".to_string(),
                "rent".to_string(),
                Kind::Expense,
                40000,
            ),
            Operation::new(
                "2026-12-05".to_string(),
                "salary".to_string(),
                Kind::Income,
                500000,
            ),
        ];
        let path1 = "test_compare_diff_len.csv";
        let path2 = "test_compare_diff_len.txt";
        create_test_file(path1, &Format::Csv, &ops);
        create_test_file(path2, &Format::Text, &ops2);
        let mut metadata = Metadata::new();
        let read_path = ReadPath::new(path1);
        let read_path2 = ReadPath::new(path2);
        let compare = Compare {};
        let mut tx = tx_chain!(read_path, read_path2, compare);
        let _result = tx.apply(&mut metadata);
        assert_eq!(metadata.result, "Списки транзакций имеют разную длину 2 3");

        fs::remove_file(path1).unwrap();
        fs::remove_file(path2).unwrap();
    }

    #[test]
    fn test_compare_operations_diff_category() {
        let ops = vec![
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
            Operation::new(
                "2026-04-02".to_string(),
                "rent".to_string(),
                Kind::Expense,
                40000,
            ),
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
        ];
        let ops2 = vec![
            Operation::new(
                "2026-04-01".to_string(),
                "salary".to_string(),
                Kind::Income,
                120000,
            ),
            Operation::new(
                "2026-04-02".to_string(),
                "rent".to_string(),
                Kind::Expense,
                40000,
            ),
            Operation::new(
                "2026-04-01".to_string(),
                "rent".to_string(),
                Kind::Expense,
                120000,
            ),
        ];
        let path1 = "test_compare_diff_category.csv";
        let path2 = "test_compare_diff_category.txt";
        create_test_file(path1, &Format::Csv, &ops);
        create_test_file(path2, &Format::Text, &ops2);
        let mut metadata = Metadata::new();
        let read_path = ReadPath::new(path1);
        let read_path2 = ReadPath::new(path2);
        let compare = Compare {};
        let mut tx = tx_chain!(read_path, read_path2, compare);
        let _result = tx.apply(&mut metadata);
        assert_eq!(
            metadata.result,
            "Транзакции отличаются на позиции 3: category: salary != rent"
        );

        fs::remove_file(path1).unwrap();
        fs::remove_file(path2).unwrap();
    }

    #[test]
    fn test_convert_operations_ok() {
        let data_csv = "date,category,kind,amount\n2026-04-01,salary,income,120000\n2026-04-02,rent,expense,40000\n";
        let mut cursor_in = Cursor::new(&data_csv[..]);
        let buffer = Vec::new();
        let mut cursor_out = Cursor::new(buffer);
        let mut metadata = Metadata::new();
        let read_source = ReadSource::new(Format::Csv, &mut cursor_in);
        let write_source = WriteSource::new(Format::Text, &mut cursor_out);
        let mut tx = tx_chain!(read_source, write_source);
        tx.apply(&mut metadata).unwrap();
        assert_eq!(
            cursor_out.get_ref().as_slice(),
            "2026-04-01;salary;income;120000\n2026-04-02;rent;expense;40000\n".as_bytes()
        );
    }

    fn create_test_file(path: &str, format: &Format, ops: &Vec<Operation>) {
        let mut f = File::create(path).unwrap();
        match format {
            Format::Csv => csv_format::write_operations(&mut f, ops).unwrap(),
            Format::Text => text_format::write_operations(&mut f, ops).unwrap(),
            Format::Bin => bin_format::write_operations(&mut f, ops).unwrap(),
        }
    }
}
