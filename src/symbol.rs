use std::fmt::{self};
use crate::config::{CONFIG};

// Символ (терминал или нетерминал)
#[derive(Eq, Hash, Clone, PartialEq, Debug)]
pub enum Symbol {
    Terminal(String),
    NonTerminal(String)
}

impl Symbol {
    pub fn new(string: &str) -> Self {
        if is_terminal(string) {
            Symbol::Terminal(string.to_string())
        } else {
            Symbol::NonTerminal(string.to_string())
        }
    }

    pub fn _to_str(&self) -> &str {
        match self {
            Symbol::NonTerminal(s) => s,
            Symbol::Terminal(s) => s
        }
    }
}

impl From<&str> for Symbol {
    fn from(value: &str) -> Self {
        Symbol::new(value)
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Symbol::NonTerminal(s) => write!(f, "{}", s),
            Symbol::Terminal(s) => write!(f, "{}", s)
        }
    }
}

fn is_terminal(symbol: &str) -> bool {
    if CONFIG.is_special(&symbol) {
        return true
    }
    let is_uppercase = symbol.len() == 1 && symbol.chars().next().unwrap().is_ascii_uppercase();
    let is_bracketed = symbol.len() >= 3 && symbol.starts_with('[') && symbol.ends_with(']');
    if is_uppercase || is_bracketed {
        return false
    }
    return true
}