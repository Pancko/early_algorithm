use crate::rule::{Rule};

// Путь из нетерминала до определенного слова
#[derive(Clone, PartialEq, Debug)]
pub struct Derivation {
    pub length: i32,                                 // Длина пути
    pub path_rules: Vec<Rule>,                       // Правила
    pub path_words: Vec<Vec<String>>,                // Последовательность слов
    pub word: Vec<String>,                           // Конечное слово
}

impl Default for Derivation {
    fn default() -> Self {
        Self {
            length: 0,
            path_rules: Vec::new(),
            path_words: Vec::new(),
            word: Vec::new(),
        }
    }
}