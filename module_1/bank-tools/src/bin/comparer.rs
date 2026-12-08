use bank_tools::model::Metadata;
use bank_tools::{Compare, ReadPath, Transaction, tx_chain};
use std::io;
use std::io::{BufRead, Write, stdin};

fn main() {
    println!("=== Bank CLI Tools ===");
    println!("Команды:");
    println!(
        "  compare <path_to_file1> <path_to_file2>        - сравнить список транзакций в 2-х файлах"
    );
    println!("  exit                                      - выйти");

    let stdin = stdin();
    let mut stdout = io::stdout();

    loop {
        print!("> ");
        stdout.flush().unwrap();

        let mut input = String::new();
        // read_line возвращает 0 байт при EOF (например, Ctrl+D) — выходим из цикла
        if stdin.lock().read_line(&mut input).unwrap() == 0 {
            break;
        }

        let args: Vec<&str> = input.as_str().trim().split_whitespace().collect();
        if args.len() == 0 {
            continue;
        }
        match args[0] {
            "compare" => {
                if args.len() < 3 {
                    println!("Пример: compare test_file.csv test_file.txt");
                    continue;
                }
                let mut metadata = Metadata::new();
                let read_path = ReadPath::new(args[1]);
                let read_path2 = ReadPath::new(args[2]);
                let compare = Compare {};
                let mut tx = tx_chain!(read_path, read_path2, compare);
                match tx.apply(&mut metadata) {
                    Ok(_) => (),
                    Err(e) => {
                        println!("Ошибка конвертации {}", e.to_string());
                        continue;
                    }
                }
            }
            "exit" => break,
            _ => println!("Неизвестная команда: '{}'", args[0]),
        }
    }

    println!("Выход.");
}
