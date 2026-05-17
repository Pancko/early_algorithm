use std::io::{self, Write};

mod symbol;
mod rule;
mod dotrule;
mod earlytable;
mod derivation;
mod cf_grammar;
mod config;
mod macros;

fn main() {
    let mut grammar = cf_grammar::CFGrammar::new();

    print!("Введите имя файла с грамматикой: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Не удалось прочитать строку");
    let file_name = input.trim();

    if let Err(e) = grammar.read_from_file(file_name) {
        eprintln!("Ошибка чтения файла: {}", e);
        return;
    }

    println!("{}", grammar);

    loop {
        print!("Введите слово для проверки: ");
        io::stdout().flush().unwrap();

        input.clear();
        io::stdin().read_line(&mut input).expect("Не удалось прочитать строку");
        let word = input.trim();

        let result = grammar.early(word);
        println!("Результат: {}", result);
    }
}