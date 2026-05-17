use std::collections::{HashSet};
use std::fmt::{self};
use crate::dotrule::{DotRule};

#[derive(Clone, Debug)]
pub struct EarlyTable {
    pub table: Vec<Vec<HashSet<DotRule>>>,
    pub n: i32
}

impl fmt::Display for EarlyTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = self.n as usize;
        // Проверка размерности таблицы (строк должно быть n+1)
        if self.table.len() != n + 1 {
            writeln!(f, "Ошибка: размерность таблицы не соответствует n (ожидалось {}, получено {})", n + 1, self.table.len())?;
            return Ok(());
        }

        // 1. Подготовка строкового содержимого для каждой ячейки и вычисление максимальной ширины столбцов
        let mut cell_content = vec![vec![String::new(); n + 1]; n + 1];
        let mut col_width = vec![0; n + 1];

        for i in 0..=n {
            for j in 0..=n {
                if j < i {
                    cell_content[i][j] = String::new(); // нижняя диагональ
                } else {
                    let set = &self.table[i][j - i];
                    if set.is_empty() {
                        cell_content[i][j] = "∅".to_string();
                    } else {
                        let rules_str = set.iter()
                            .map(|r| format!("{}", r))
                            .collect::<Vec<_>>()
                            .join(", ");
                        cell_content[i][j] = rules_str;
                    }
                    let len = cell_content[i][j].len();
                    if len > col_width[j] {
                        col_width[j] = len;
                    }
                }
            }
        }

        // Добавляем небольшой отступ (по 1 пробелу с каждой стороны)
        let col_width: Vec<usize> = col_width.iter().map(|&w| w + 2).collect();

        // 2. Заголовок таблицы (номера столбцов)
        write!(f, "{:>4} |", "")?; // отступ под номера строк
        for j in 0..=n {
            write!(f, " {:^width$} ", j, width = col_width[j] - 2)?;
        }
        writeln!(f)?;

        // 3. Разделительная линия
        write!(f, "{:>4} |-", "")?;
        for j in 0..=n {
            write!(f, "{:-<width$}-", "", width = col_width[j])?;
        }
        writeln!(f)?;

        // 4. Вывод строк
        for i in 0..=n {
            write!(f, "{:>3} |", i)?;
            for j in 0..=n {
                if j < i {
                    // Пустая ячейка нижней диагонали
                    write!(f, " {:>width$} ", "", width = col_width[j] - 2)?;
                } else {
                    let content = &cell_content[i][j];
                    write!(f, " {:width$} ", content, width = col_width[j] - 2)?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl EarlyTable {
    pub fn new(n: usize) -> Self {
        Self { 
            table:  {
                let mut m: Vec<Vec<HashSet<DotRule>>> = Vec::with_capacity(n);

                for i in 0..n {
                    // В строке i храним элементы от столбца i до n-1 (включая диагональ)
                    let row_len = n - i;
                    let mut row = Vec::with_capacity(row_len);
                    for _ in 0..row_len {
                        row.push(HashSet::new());
                    }
                    m.push(row);
                }

                m
            },
            n: (n - 1) as i32
        }
    }
    // Получить элемент M[i,j]
    pub fn get_element(&self, i: usize, j: usize) -> Option<&HashSet<DotRule>> {
        if i <= j && i < self.table.len() && j < self.table.len() {
            Some(&self.table[i][j - i])
        } else {
            None
        }
    }
    // Получить элемент M[i,j] для изменения
    pub fn get_element_mut(&mut self, i: usize, j: usize) -> Option<&mut HashSet<DotRule>> {
        if i <= j && i < self.table.len() && j < self.table.len() {
            Some(&mut self.table[i][j - i])
        } else {
            None
        }
    }
    // Добавить элемент в M[i,j]
    pub fn add_element(&mut self, dot_rule: DotRule) -> bool {
        let i = dot_rule.i as usize;
        let j = dot_rule.j as usize;
        if i <= j && i < self.table.len() && j < self.table.len() {
            self.table[i][j - i].insert(dot_rule)
        } else {
            false
        }
    }
}
