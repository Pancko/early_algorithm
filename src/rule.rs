use std::fmt::{self};
use crate::symbol::{Symbol};

// Правило из КС-грамматики
#[derive(Eq, Hash, Clone, PartialEq, Debug)]
pub struct Rule {
    pub left_part: Symbol,                 // Левая часть правила
    pub right_part: Vec<Symbol>,           // Правая часть правила
    pub terminals_count: usize,            // Счетчик терминалов
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            left_part: Symbol::NonTerminal(String::new()),
            right_part: Vec::new(),
            terminals_count: 0,
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for sym in self.right_part.clone() {
            write!(f, "{}", sym)?;
        }
        Ok(())
    }
}

impl Rule {
    pub fn new(left_part: Symbol, right_part: Vec<Symbol>) -> Self {
        Self {
            left_part,
            right_part,
            terminals_count: 0,
        }
    }
}
