use bank_tools::format::Format;
use bank_tools::model::Metadata;
use bank_tools::{ReadSource, Transaction, WriteSource, get_input, tx_chain};
use std::io;
use std::io::{BufRead, Read, Write, stdin};
use std::str::FromStr;

fn main() {
    println!("=== Bank CLI Tools ===");
    println!("Команды:");
    println!(
        "  convert <format_from> <format_to> <file_name>        - конвертировать из файла в указанный формат"
    );
    println!(
        "  convert <format_from> <format_to>                    - конвертировать из stdin в указанный формат"
    );
    println!("  exit                                                 - выйти");

    let stdin = stdin();
    let mut stdout = io::stdout();

    loop {
        print!("> ");
        match stdout.flush() {
            Ok(_) => {}
            Err(error) => {
                println!("Ошибка вывода в stdout: {}", error);
                continue;
            }
        }
        let mut input = String::new();
        // read_line возвращает 0 байт при EOF (например, Ctrl+D) — выходим из цикла
        if let Ok(value) = stdin.lock().read_line(&mut input)
            && value == 0
        {
            break;
        }
        let args: Vec<&str> = input.as_str().trim().split_whitespace().collect();
        if args.is_empty() {
            println!("Пример: convert text csv test_file.txt");
            println!("Или:    convert text csv");
            println!("<Enter> 2026-04-02,rent,expense,40000 <Enter>");
            continue;
        }
        match args[0] {
            "convert" => {
                if args.len() < 3 {
                    println!("Пример: convert text csv");
                    continue;
                }
                let format_from = match Format::from_str(args[1]) {
                    Ok(f) => f,
                    Err(e) => {
                        println!("Ошибка чтения формата '{}': {}", args[1], e.as_str());
                        continue;
                    }
                };
                let format_to = match Format::from_str(args[2]) {
                    Ok(f) => f,
                    Err(e) => {
                        println!("Ошибка чтения формата '{}': {}", args[2], e.as_str());
                        continue;
                    }
                };
                let mut metadata = Metadata::new();
                let mut input: Box<dyn Read> = match get_input(&args) {
                    Ok(i) => i,
                    Err(e) => {
                        println!("Ошибка открытия файла '{}': {}", args[3], e);
                        continue;
                    }
                };
                let mut output = Box::new(io::stdout());
                let read_source = ReadSource::new(format_from, &mut input);
                let write_source = WriteSource::new(format_to, &mut output);
                let mut tx = tx_chain!(read_source, write_source);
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
