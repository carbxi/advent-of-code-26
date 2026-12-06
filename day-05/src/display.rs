use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub enum Operator {
    Append(u32),
    Mult(u32),
    Div(u32),
    Sub(u32, u32),
    Oct,
    Back,
}

impl Operator {
    pub fn get_input() -> Vec<Operator> {
        type Op = Operator;
        vec![
            Op::Append(9),
            Op::Mult(6),
            Op::Append(8),
            Op::Div(2),
            Op::Mult(7),
            Op::Sub(1, 9),
            Op::Sub(0, 5),
            Op::Oct,
            Op::Back,
        ]
    }
}

#[derive(Default, Clone, Copy)]
pub struct Display(u32);

impl Display {
    pub fn get(&self) -> u32 {
        self.0
    }

    fn get_digits(&self) -> Vec<u32> {
        let mut n = self.0;
        if n == 0 {
            return vec![0];
        }
        let mut digits = Vec::new();
        while n > 0 {
            digits.push(n % 10);
            n /= 10;
        }
        digits.reverse();
        digits
    }

    fn append(&self, n: u32) -> u32 {
        if self.0 == 0 {
            return n;
        }
        10 * self.0 + n
    }

    fn mult(&self, n: u32) -> u32 {
        self.0 * n
    }

    fn div(&self, n: u32) -> u32 {
        self.0 / n
    }

    fn sub(&self, a: u32, b: u32) -> u32 {
        let mut digits = self.get_digits();
        digits
            .iter_mut()
            .filter(|&&mut d| d == a)
            .for_each(|d| *d = b);
        digits.into_iter().fold(0, |acc, d| 10 * acc + d)
    }

    fn oct(&self) -> u32 {
        format!("{:o}", self.get()).parse().unwrap()
    }

    fn back(&self) -> u32 {
        self.0 / 10
    }

    pub fn exec(&self, op: &Operator) -> u32 {
        type Op = Operator;
        match op {
            Op::Append(n) => self.append(*n),
            Op::Mult(n) => self.mult(*n),
            Op::Div(n) => self.div(*n),
            Op::Sub(a, b) => self.sub(*a, *b),
            Op::Oct => self.oct(),
            Op::Back => self.back(),
        }
    }

    pub fn exec_max_digits(&self, op: &Operator, max_digits: u32) -> Option<u32> {
        let result = self.exec(op);
        if result.checked_ilog10().unwrap_or(0) < max_digits {
            Some(result)
        } else {
            None
        }
    }
}

pub fn part_one(ops: &[Operator]) -> u32 {
    let mut found = HashMap::<u32, u32>::new();
    part_one_helper(ops, &mut found, Display::default(), 0, 3);
    found.keys().sum()
}

fn part_one_helper(
    ops: &[Operator],
    found: &mut HashMap<u32, u32>,
    display: Display,
    depth: u32,
    max_depth: u32,
) {
    if depth > max_depth {
        return;
    }
    *found.entry(display.0).or_insert(0) = depth;
    for op in ops {
        let val = display.exec(op);
        if found.get(&val).is_none_or(|&d| depth + 1 < d) {
            part_one_helper(ops, found, Display(val), depth + 1, max_depth);
        }
    }
}

pub fn part_two(ops: &[Operator]) -> u32 {
    let mut found = HashSet::<u32>::new();
    part_two_helper(ops, &mut found, Display(0));
    found.iter().sum()
}

fn part_two_helper(ops: &[Operator], found: &mut HashSet<u32>, display: Display) {
    found.insert(display.0);
    for op in ops {
        if let Some(val) = display.exec_max_digits(op, 4)
            && !found.contains(&val)
        {
            part_two_helper(ops, found, Display(val))
        }
    }
}
