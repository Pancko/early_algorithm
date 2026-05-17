use std::fmt::{self};
use crate::rule::{Rule};

#[derive(Eq, Hash, Clone, PartialEq, Debug)]
pub struct DotRule {
    pub rule: Rule,
    pub dot: usize, // расположение точки, перед символом с индексом dot
    pub i: i32,
    pub j: i32
}

impl fmt::Display for DotRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> ", self.rule.left_part)?;
        let right = &self.rule.right_part;
        for (i, sym) in right.iter().enumerate() {
            if i == self.dot {
                write!(f, "·")?; // печатаем точку перед символом
            }
            write!(f, "{}", sym)?;
        }
        if self.dot == right.len() {
            write!(f, "·")?; // точка в конце
        }
        Ok(())
    }
}

impl DotRule {
    pub fn _new(rule: Rule, dot: usize, i: i32, j: i32) -> Self {
        Self { rule, dot, i, j}
    }
}
