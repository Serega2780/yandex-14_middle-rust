use bank_tools::model::Metadata;
use bank_tools::{Compare, ReadPath, Transaction, tx_chain};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        println!("Неверное число аргументов! Пример запуска: comparer test_file.csv test_file.txt");
    } else {
        let mut metadata = Metadata::new();
        let read_path = ReadPath::new(args[1].as_str());
        let read_path2 = ReadPath::new(args[2].as_str());
        let compare = Compare {};
        let mut tx = tx_chain!(read_path, read_path2, compare);
        match tx.apply(&mut metadata) {
            Ok(_) => (),
            Err(e) => {
                println!("Ошибка сравнения {}", e.to_string());
            }
        }
    }
}
