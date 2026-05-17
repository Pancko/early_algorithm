#[macro_export]
macro_rules! log_and_print {
    ($($arg:tt)*) => {{
        let s = format!($($arg)*);
        print!("{}", s);
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("early_table.log")
            .expect("не удалось открыть лог");
        use std::io::Write;
        write!(file, "{}", s).expect("ошибка записи в лог");
    }};
}