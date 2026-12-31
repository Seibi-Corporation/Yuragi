use std::collections::HashMap;

use super::super::models::Signal;

/// What one line of a program does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Mov,
    /// Two numbers, and the answer stays in the first one.
    Sum(Sum),
    /// Like a subtraction, but it only looks.
    Cmp,
    Inc,
    Dec,
    Not,
    Jump(When),
    Call,
    Ret,
    Push,
    Pop,
    In,
    Out,
    Nop,
    Hlt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sum {
    Add,
    Sub,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    Mul,
    Div,
}

/// When a jump is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum When {
    Always,
    Zero,
    NotZero,
    Carry,
    NoCarry,
}

/// Where a number comes from, or where it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Register(usize),
    Number(u64),
    /// The memory in this place, or in the one that a register says.
    At(u64),
    AtRegister(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub operation: Operation,
    pub operands: Vec<Operand>,
    /// As it was written, to show it.
    pub text: String,
}

/// Why a program is not understood, and in what line, from one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeProblem {
    pub line: usize,
    pub kind: CodeProblemKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeProblemKind {
    UnknownOrder(String),
    UnknownWord(String),
    /// It needs another number of things, or it cannot write there.
    WrongOperands(String),
}

/// Turns the words of a program into what a processor does.
pub struct Assembler;

impl Assembler {
    pub const REGISTERS: [&str; 4] = ["a", "b", "c", "d"];

    pub fn read(code: &str) -> Result<Vec<Instruction>, CodeProblem> {
        let mut labels = HashMap::new();
        let mut lines = Vec::new();
        for (line, text) in (1..).zip(code.lines()) {
            let mut text = without_comment(text).trim();
            while let Some((label, rest)) = text.split_once(':')
                && is_name(label.trim())
            {
                labels.insert(label.trim().to_lowercase(), lines.len());
                text = rest.trim();
            }
            if !text.is_empty() {
                lines.push((line, text));
            }
        }
        lines
            .into_iter()
            .map(|(line, text)| {
                instruction(text, &labels).map_err(|kind| CodeProblem { line, kind })
            })
            .collect()
    }
}

/// A quote can have a semicolon in it.
fn without_comment(text: &str) -> &str {
    let mut before = None;
    for (index, letter) in text.char_indices() {
        if letter == ';' && before != Some(QUOTE) {
            return &text[..index];
        }
        before = Some(letter);
    }
    text
}

const QUOTE: char = '\'';

fn is_name(word: &str) -> bool {
    word.starts_with(|letter: char| letter.is_alphabetic() || letter == '_')
        && word.chars().all(|letter| letter.is_alphanumeric() || letter == '_')
}

/// The things after an order, between commas. A quoted comma is a letter.
fn pieces(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    let letters: Vec<_> = text.char_indices().collect();
    for (place, (index, letter)) in letters.iter().enumerate() {
        let is_quoted = place > 0
            && letters[place - 1].1 == QUOTE
            && letters.get(place + 1).is_some_and(|next| next.1 == QUOTE);
        if *letter == ',' && !is_quoted {
            found.push(text[start..*index].trim());
            start = index + 1;
        }
    }
    let last = text[start..].trim();
    if !last.is_empty() || !found.is_empty() {
        found.push(last);
    }
    found
}

fn instruction(
    text: &str,
    labels: &HashMap<String, usize>,
) -> Result<Instruction, CodeProblemKind> {
    let (word, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let word = word.to_lowercase();
    // What it does, how many things it needs, and if it writes in the first.
    let (operation, counts, writes) =
        order(&word).ok_or_else(|| CodeProblemKind::UnknownOrder(word.clone()))?;
    let operands = pieces(rest)
        .into_iter()
        .map(|piece| {
            operand(piece, labels).ok_or_else(|| CodeProblemKind::UnknownWord(piece.to_owned()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let is_a_number = matches!(operands.first(), Some(Operand::Number(_)));
    if !counts.contains(&operands.len()) || (writes && is_a_number) {
        return Err(CodeProblemKind::WrongOperands(word));
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(&' '.to_string());
    Ok(Instruction { operation, operands, text })
}

fn order(word: &str) -> Option<(Operation, std::ops::RangeInclusive<usize>, bool)> {
    let sum = |sum| (Operation::Sum(sum), 2..=2, true);
    let jump = |when| (Operation::Jump(when), 1..=1, false);
    Some(match word {
        "mov" => (Operation::Mov, 2..=2, true),
        "add" => sum(Sum::Add),
        "sub" => sum(Sum::Sub),
        "and" => sum(Sum::And),
        "or" => sum(Sum::Or),
        "xor" => sum(Sum::Xor),
        "shl" => sum(Sum::Shl),
        "shr" => sum(Sum::Shr),
        "mul" => sum(Sum::Mul),
        "div" => sum(Sum::Div),
        "cmp" => (Operation::Cmp, 2..=2, false),
        "inc" => (Operation::Inc, 1..=1, true),
        "dec" => (Operation::Dec, 1..=1, true),
        "not" => (Operation::Not, 1..=1, true),
        "jmp" => jump(When::Always),
        "jz" => jump(When::Zero),
        "jnz" => jump(When::NotZero),
        "jc" => jump(When::Carry),
        "jnc" => jump(When::NoCarry),
        "call" => (Operation::Call, 1..=1, false),
        "ret" => (Operation::Ret, 0..=0, false),
        "push" => (Operation::Push, 1..=1, false),
        "pop" => (Operation::Pop, 1..=1, true),
        "in" => (Operation::In, 1..=1, true),
        "out" => (Operation::Out, 1..=2, false),
        "nop" => (Operation::Nop, 0..=0, false),
        "hlt" => (Operation::Hlt, 0..=0, false),
        _ => return None,
    })
}

fn operand(piece: &str, labels: &HashMap<String, usize>) -> Option<Operand> {
    if let Some(inside) = piece.strip_prefix('[') {
        return match operand(inside.strip_suffix(']')?.trim(), labels)? {
            Operand::Register(index) => Some(Operand::AtRegister(index)),
            Operand::Number(number) => Some(Operand::At(number)),
            _ => None,
        };
    }
    if let Some(quoted) = piece.strip_prefix(QUOTE) {
        let letter = quoted.strip_suffix(QUOTE)?;
        let mut letters = letter.chars();
        let number = u32::from(letters.next()?);
        return letters.next().is_none().then_some(Operand::Number(number.into()));
    }
    let word = piece.to_lowercase();
    if let Some(index) = Assembler::REGISTERS.iter().position(|name| *name == word) {
        return Some(Operand::Register(index));
    }
    if let Some(place) = labels.get(&word) {
        return u64::try_from(*place).ok().map(Operand::Number);
    }
    number(&word).map(Operand::Number)
}

/// In ten, or in sixteen and two as `0x1f` and `0b101`. One under zero is the
/// same bits seen in another way.
fn number(word: &str) -> Option<u64> {
    let mut digits = word.chars();
    if let (Some('0'), Some(base)) = (digits.next(), digits.next()) {
        let base = match base {
            'x' => Some(16),
            'b' => Some(2),
            _ => None,
        };
        if let Some(base) = base {
            return u64::from_str_radix(digits.as_str(), base).ok();
        }
    }
    match word.strip_prefix('-') {
        Some(rest) => rest.parse::<u64>().ok().map(|value| value.wrapping_neg() & Signal::mask(64)),
        None => word.parse().ok(),
    }
}
