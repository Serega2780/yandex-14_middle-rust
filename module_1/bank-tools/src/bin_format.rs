use std::io::{self, Read, Write};

use crate::error::CustomError;
use crate::model::{Category, Kind, Operation};

fn write_u32_le<W: Write>(w: &mut W, v: u32) -> io::Result<()> {
    w.write_all(&v.to_le_bytes())
}

fn read_u32_le<R: Read>(r: &mut R) -> io::Result<u32> {
    let mut buf = [0u8; 4];
    r.read_exact(&mut buf)?;
    Ok(u32::from_le_bytes(buf))
}

fn write_i64_le<W: Write>(w: &mut W, v: i64) -> io::Result<()> {
    w.write_all(&v.to_le_bytes())
}

fn read_i64_le<R: Read>(r: &mut R) -> io::Result<i64> {
    let mut buf = [0u8; 8];
    r.read_exact(&mut buf)?;
    Ok(i64::from_le_bytes(buf))
}

fn write_string<W: Write>(w: &mut W, s: &str) -> io::Result<()> {
    let bytes = s.as_bytes();
    let len = u32::try_from(bytes.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "string too long"))?;
    write_u32_le(w, len)?;
    w.write_all(bytes)
}

fn read_string<R: Read>(r: &mut R) -> io::Result<String> {
    let len = read_u32_le(r)? as usize;
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    String::from_utf8(buf).map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid utf-8"))
}

fn category_to_u8(c: &Category) -> u8 {
    match c {
        Category::Salary => 0,
        Category::Rent => 1,
    }
}

fn category_from_u8(v: u8) -> Result<Category, CustomError> {
    match v {
        0 => Ok(Category::Salary),
        1 => Ok(Category::Rent),
        _ => Err(CustomError::UnknownCategory(format!(
            "unknown category tag: {}",
            v
        ))),
    }
}

fn kind_to_u8(k: &Kind) -> u8 {
    match k {
        Kind::Income => 0,
        Kind::Expense => 1,
    }
}

fn kind_from_u8(v: u8) -> Result<Kind, CustomError> {
    match v {
        0 => Ok(Kind::Income),
        1 => Ok(Kind::Expense),
        _ => Err(CustomError::UnknownKind(format!("unknown kind tag: {}", v))),
    }
}

/// Функция для записи во Writer бинарного формата
pub fn write_operations<W: Write>(
    writer: &mut W,
    operations: &[Operation],
) -> Result<(), CustomError> {
    write_u32_le(writer, operations.len() as u32)
        .map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;

    for op in operations {
        write_string(writer, &op.date)
            .map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;
        writer
            .write_all(&[category_to_u8(&op.category)])
            .map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;
        writer
            .write_all(&[kind_to_u8(&op.kind)])
            .map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;
        write_i64_le(writer, op.amount)
            .map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;
    }

    Ok(())
}

/// Функция для чтения из Reader бинарного формата
pub fn read_operations<R: Read>(reader: &mut R) -> Result<Vec<Operation>, CustomError> {
    let count = read_u32_le(reader).map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;

    let mut operations = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let date =
            read_string(reader).map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;

        let mut tag = [0u8; 1];
        reader
            .read_exact(&mut tag)
            .map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;
        let category = category_from_u8(tag[0])?;

        reader
            .read_exact(&mut tag)
            .map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;
        let kind = kind_from_u8(tag[0])?;

        let amount =
            read_i64_le(reader).map_err(|e| CustomError::WrongRecordFormat(e.to_string()))?;

        operations.push(Operation::new(date, category, kind, amount));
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
        let file_path = "test_read_ok.bin";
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
    fn test_read_write_operations_nok() {
        let file_path = "test_read_nok.bin";
        File::create(file_path).unwrap();

        let mut f = File::open(file_path).unwrap();
        let ops = read_operations(&mut f);
        assert!(matches!(
            ops.unwrap_err(),
            CustomError::WrongRecordFormat(_)
        ));

        fs::remove_file(file_path).unwrap();
    }
}
