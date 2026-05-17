use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::{self};
use std::path::Path;
use std::fs::File;
use std::io::{BufRead, BufReader};
use regex::Regex;
use crate::log_and_print;

use crate::config::{CONFIG};
use crate::symbol::{Symbol};
use crate::rule::{Rule};
use crate::dotrule::{DotRule};
use crate::earlytable::{EarlyTable};
use crate::derivation::{Derivation};


// Основная структура - КС-грамматика
pub struct CFGrammar {
    starting_non_terminal: Option<Symbol>,                          // S
    non_terminals: HashMap<Symbol, Vec<Derivation>>,              // N
    // shortest_path: HashMap<Symbol, Derivation>,                   // Кратчайшие пути для нетерминалов
    // useless_non_terminals: HashSet<Symbol>,                     // "Плохие" нетерминалы
    terminals: HashSet<Symbol>,                             // Sigma
    rules: HashMap<Symbol, Vec<Rule>>,                                       // P
    // pathes_amount: usize,                                   // Количество путей
    // words: HashSet<String>,                                 // Сгенерированные слова
}

impl Default for CFGrammar {
    fn default() -> Self {
        Self {
            starting_non_terminal: Option::None,
            non_terminals: HashMap::new(),
            // shortest_path: HashMap::new(),
            // useless_non_terminals: HashSet::new(),
            terminals: HashSet::new(),
            rules: HashMap::new(),
            // pathes_amount: 0,
            // words: HashSet::new(),
        }
    }
}

impl fmt::Display for CFGrammar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (nonterm, rules) in &self.rules {
            // Выводим левую часть -> 
            write!(f, "{} -> ", nonterm)?;

            // Перебираем правила, разделяя " | "
            for (i, rule) in rules.iter().enumerate() {
                if i > 0 {
                    write!(f, " | ")?;
                }
                write!(f, "{}", rule)?;
            }
            // Переход на новую строку после каждого нетерминала
            writeln!(f)?;
        }
        Ok(())
    }
}

impl CFGrammar {
    pub fn new() -> Self {
        Self::default()
    }

    // Считывание грамматики из файла
    pub fn read_from_file(&mut self, file_name: &str) -> Result<(), Box<dyn std::error::Error>> {

        let file_path = Path::new(file_name);

        let file = File::open(file_path)?;
        let reader = BufReader::new(file);

        for line_result in reader.lines() {
            let line = line_result?;
            let _ = self.add_rules_from_string(&line);
        }

        Ok(())
    }

    // Получение правила из строки
    pub fn add_rules_from_string(&mut self, string: &str) -> Result<(), String> {
        // Разделение строки и проверка наличия корректного синтаксиса правила
        // left_part -> right_parts
        let parts: Vec<&str> = string.splitn(2, "->").collect();
        if parts.len() != 2 {
            return Err("Не найден разделитель '->'".to_string());
        }
        // Проверка левой части правила
        let left_part = parts[0].trim();

        let is_uppercase = left_part.len() == 1 && left_part.chars().next().unwrap().is_ascii_uppercase();
        let is_bracketed = left_part.len() >= 3 && left_part.starts_with('[') && left_part.ends_with(']');
        if !(is_uppercase || is_bracketed) {
            return Err(format!("Некорректная левая часть правила: {}", left_part));
        }
        let left_symbol = Symbol::from(left_part);
        // Проверка правых частей правил
        let right_raw = parts[1].trim();
        if right_raw.is_empty() {
            return Err("Правая часть правила пуста".to_string());
        }

        let right_blocks: Vec<&str> = right_raw.split("|").collect();

        // Регулярное выражение для разбора правых частей правил
        let re = Regex::new(r"(\[[^\]]*\]|/\*.*?\*/|.)").unwrap();

        for block in right_blocks {
            let block = block.trim();
            let mut right_part = Vec::new();
            for s in re.captures_iter(block){
                if Symbol::from(&s[0])._to_str() != CONFIG.epsilon {
                    right_part.push(Symbol::from(&s[0]));
                }
            }
            
            self.add_rule(&Rule::new(left_symbol.clone(), right_part));
        }

        Ok(())
    }

    // Добавление правила в грамматику
    pub fn add_rule(&mut self, new_rule: &Rule) {
        let symbol: Symbol = new_rule.left_part.clone();

        if self.starting_non_terminal.is_none(){
            self.starting_non_terminal = Some(symbol.clone());
        }

        if !self.non_terminals.contains_key(&symbol) {
            self.non_terminals.insert(symbol.clone(), vec![]);
        }

        for sym in &new_rule.right_part {
            match sym {
                Symbol::Terminal(_s) => {
                    if !self.terminals.contains(&sym) {
                        self.terminals.insert(sym.clone());
                    }
                },
                Symbol::NonTerminal(_s) => {
                    if !self.non_terminals.contains_key(&sym) {
                        self.non_terminals.insert(sym.clone(), vec![]);
                    }
                }
            }
        }  

        if self.rules.contains_key(&symbol) {
            let vec = self.rules.get_mut(&symbol).unwrap();
            vec.push(new_rule.clone());
        } else {
            self.rules.insert(symbol, vec![new_rule.clone()]);
        }
    }

    pub fn early(&mut self, word: &str) -> bool {
        let n: usize = word.len() + 1;
        let v: Vec<char> = word.chars().collect();
        let mut m = EarlyTable::new(n);
        let mut situation: DotRule; 

        let (i, mut j) = (0, 0);
        let cell = m.get_element_mut(i, j).unwrap();

        let mut new_elements: VecDeque<DotRule> = VecDeque::new();

        // Шаг A
        for rule in self.rules.get_mut(&self.starting_non_terminal.clone().unwrap()).unwrap() {
            situation = DotRule { rule: rule.clone(), dot: 0, i: i as i32, j: j as i32};
            cell.insert(situation.clone());
            new_elements.push_back(situation.clone());
        }

        while new_elements.len() > 0 {
            situation = new_elements.pop_front().unwrap();
            j = situation.j as usize;
            let symbol = if j < word.len() {&v[j].to_string()} else {""};
            let additional_elems = self.check_conditions(&situation, &mut m, symbol);
            new_elements.append(&mut VecDeque::from(additional_elems));
        }

        log_and_print!("{}", m);

        let cell = m.get_element(0, n - 1).unwrap();
        for elem in cell {
            if elem.rule.right_part.len() == elem.dot && elem.rule.left_part == self.starting_non_terminal.clone().unwrap() {
                return true;
            } 
        }

        false
    }

    fn check_conditions(&self, situation: &DotRule, table: &mut EarlyTable, symbol: &str) -> Vec<DotRule> {
        let mut result = Vec::new();
        let i = situation.i as usize;
        let j = situation.j as usize;
        let n = (table.n + 1) as usize; // полная размерность таблицы (количество позиций)

        let rule = situation.rule.clone();
        let dot = situation.dot;

        if dot == rule.right_part.len() {
            for k in 0..(j + 1) {
                if let Some(cell) = table.get_element(k, i).cloned() {
                    for elem in cell {
                        if elem.dot < elem.rule.right_part.len() && elem.rule.right_part[elem.dot] == rule.left_part {
                            let new_rule = DotRule {
                                rule: elem.rule.clone(),
                                dot: elem.dot + 1,
                                i: k as i32,
                                j: j as i32,
                            };
                            if table.add_element(new_rule.clone()) {
                                result.push(new_rule);
                            }
                        }
                    }
                }
            }

            return result
        }

        let dot_symbol = &rule.right_part[dot];

        match dot_symbol {
            Symbol::Terminal(s) => {
                if s == symbol{
                    let new_rule = DotRule {
                        rule: rule.clone(),
                        dot: dot + 1,
                        i: i as i32,
                        j: (j + 1) as i32,
                    };
                    if table.add_element(new_rule.clone()) {
                        result.push(new_rule);
                    }
                } 
            }
            Symbol::NonTerminal(_) => {
                // Шаг C: завершённые правила для нетерминала
                for k in j..n {
                    if let Some(cell) = table.get_element(j, k).cloned() {
                        for elem in cell {
                            if elem.rule.left_part == *dot_symbol && elem.dot == elem.rule.right_part.len() {
                                let new_rule = DotRule {
                                    rule: rule.clone(),
                                    dot: dot + 1,
                                    i: i as i32,
                                    j: k as i32,
                                };
                                if table.add_element(new_rule.clone()) {
                                    result.push(new_rule);
                                }
                            }
                        }
                    }
                }
                // Шаг D: предсказание новых правил
                if let Some(rules) = self.rules.get(dot_symbol) {
                    for r in rules {
                        let new_rule = DotRule {
                            rule: r.clone(),
                            dot: 0,
                            i: j as i32,
                            j: j as i32,
                        };
                        if table.add_element(new_rule.clone()) {
                            result.push(new_rule);
                        }
                    }
                }
            }
        }
        result
    }
}
