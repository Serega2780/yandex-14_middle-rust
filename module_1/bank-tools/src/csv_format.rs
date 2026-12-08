use crate::error::CustomError;
use crate::model::{Category, Kind, Operation};
use std::io::{BufRead, BufReader, Read, Write};

/// Функция для записи во Writer csv формата
pub fn write_operations<W: Write>(
    writer: &mut W,
    operations: &[Operation],
) -> Result<(), CustomError> {
    let mut data = String::new();
    //записываем шапку
    data.push_str(&format!(
        "{},{},{},{}\n",
        "date", "category", "kind", "amount"
    ));

    for op in operations {
        data.push_str(&format!(
            "{},{},{},{}\n",
            op.date, op.category, op.kind, op.amount
        ));
    }
    writer
        .write_all(data.as_bytes())
        .map_err(|e| CustomError::WriteError(e.to_string()))
}

/// Функция для чтения из Reader csv формата
pub fn read_operations<R: Read>(reader: &mut R) -> Result<Vec<Operation>, CustomError> {
    let mut buf_reader = BufReader::new(reader);
    let mut operations = Vec::new();
    let mut input = String::new();
    let mut count = 0;
    loop {
        match buf_reader.read_line(&mut input) {
            Ok(s) => {
                if s == 0 && count == 0 {
                    return Err(CustomError::WrongRecordFormat(
                        "Пустой источник".to_string(),
                    ));
                }
                count += 1;
                if s == 0 || s == 1 && input == "\n" {
                    break;
                } else {
                    let parts: Vec<&str> = input.trim().split(',').collect();
                    if parts.len() == 4 {
                        let date = parts[0].to_string();
                        if date == "date".to_string() {
                            // пропускаем шапку
                            input.clear();
                            continue;
                        }
                        let category: Category = parts[1]
                            .parse::<Category>()
                            .map_err(|e| CustomError::UnknownCategory(e))?;
                        let kind: Kind = parts[2]
                            .parse::<Kind>()
                            .map_err(|e| CustomError::UnknownKind(e))?;
                        let amount: i64 = parts[3]
                            .parse::<i64>()
                            .map_err(|e| CustomError::WrongAmount(e))?;
                        operations.push(Operation::new(date, category, kind, amount));
                    }
                }
            }
            Err(e) => return Err(CustomError::ReadError(e.to_string())),
        }
        input.clear();
    }
    Ok(operations)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::fs::File;

    #[test]
    fn test_read_write_operations_ok() {
        let file_path = "test_read_ok.csv";
        {
            let mut f = File::create(file_path).unwrap();
            let ops = vec![
                Operation::new(
                    "2026-04-01".to_string(),
                    Category::Salary,
                    Kind::Income,
                    120000,
                ),
                Operation::new(
                    "2026-04-02".to_string(),
                    Category::Rent,
                    Kind::Expense,
                    40000,
                ),
            ];
            write_operations(&mut f, &ops).unwrap()
        }
        let mut f = File::open(file_path).unwrap();
        let ops = read_operations(&mut f).unwrap();
        assert_eq!(ops.len(), 2);

        fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_read_operations_error() {
        let file_path = "test_read_error.csv";
        // Создаём CSV-файл вручную
        {
            let mut f = File::create(file_path).unwrap();
            writeln!(f, "date,category,kind,amount").unwrap();
            writeln!(f, "2026-04-01,salary,income,120000").unwrap();
            writeln!(f, "2026-04-02,rent,expensive,40000").unwrap();
        }
        let mut f = File::open(file_path).unwrap();
        let ops = read_operations(&mut f);
        assert!(matches!(ops.unwrap_err(), CustomError::UnknownKind(_)));

        fs::remove_file(file_path).unwrap();
    }
}
