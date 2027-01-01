use std::collections::{BTreeMap, BTreeSet};

use super::tree::{Expression, Statement, StatementKind};
use super::{CompileProblem, CompileProblemKind, Order};

pub(super) type Done = Result<(), CompileProblem>;

/// What a name is: where its number is kept, and how many go after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Place {
    pub at: u64,
    /// Only for a list.
    pub count: Option<u64>,
}

/// A function: where each thing that it needs goes.
#[derive(Debug, Clone, Default)]
pub(super) struct Function {
    pub parts: Vec<String>,
    /// All its names, with the ones that it needs.
    pub names: BTreeMap<String, Place>,
    /// What it has to keep when it calls another one.
    pub kept: Vec<u64>,
}

/// Writes the orders of a program.
pub struct Writer {
    pub(super) orders: Vec<Order>,
    pub(super) names: BTreeMap<String, Place>,
    pub(super) functions: BTreeMap<String, Function>,
    /// The function that is being written.
    pub(super) inside: Option<String>,
    /// Where each loop ends, from the outside in.
    pub(super) loops: Vec<String>,
    /// Where each `repeat` of this function counts.
    pub(super) counts: Vec<u64>,
    pub(super) bits: u8,
    pub(super) line: usize,
    next_place: u64,
    next_label: u32,
}

impl Writer {
    /// The words of memory of a processor.
    const WORDS: u64 = 256;
    /// More orders than these nobody waits for.
    const MOST: usize = 4096;

    pub fn write(tree: &[Statement], bits: u8) -> Result<Vec<Order>, CompileProblem> {
        let mut writer = Self {
            orders: Vec::new(),
            names: BTreeMap::new(),
            functions: BTreeMap::new(),
            inside: None,
            loops: Vec::new(),
            counts: Vec::new(),
            bits,
            line: 1,
            next_place: 0,
            next_label: 0,
        };
        writer.know(tree)?;
        writer.all(tree)?;
        writer.order("hlt", &[], "")?;
        writer.all_functions(tree)?;
        Ok(writer.orders)
    }

    /// The names of the program, and then the ones of each function, before any
    /// order: a function can be used before it is written.
    fn know(&mut self, tree: &[Statement]) -> Done {
        for (name, line, count) in sets(tree) {
            self.line = line;
            let is_same = self.names.get(&name).is_none_or(|was| was.count == count);
            if !is_same {
                return self.problem(CompileProblemKind::Unexpected(name));
            }
            if !self.names.contains_key(&name) {
                let place = self.new_place(count)?;
                self.names.insert(name, place);
            }
        }
        for statement in tree {
            let StatementKind::Function(name, parts, body) = &statement.kind else { continue };
            self.line = statement.line;
            let mut function = Function { parts: parts.clone(), ..Function::default() };
            let own = sets(body);
            if let Some((list, ..)) = own.iter().find(|(.., count)| count.is_some()) {
                return self.problem(CompileProblemKind::Unexpected(list.clone()));
            }
            // A name of the program is the same one inside.
            let own = own.into_iter().map(|(name, ..)| name);
            let own = own.filter(|name| !self.names.contains_key(name));
            let all: Vec<_> = parts.iter().cloned().chain(own).collect();
            for one in all {
                if !function.names.contains_key(&one) {
                    let place = self.new_place(None)?;
                    function.kept.push(place.at);
                    function.names.insert(one, place);
                }
            }
            if self.functions.insert(name.clone(), function).is_some() {
                return self.problem(CompileProblemKind::Unexpected(name.clone()));
            }
        }
        Ok(())
    }

    pub(super) fn new_place(&mut self, count: Option<u64>) -> Result<Place, CompileProblem> {
        let at = self.next_place;
        self.next_place += count.unwrap_or(1).max(1);
        if self.next_place > Self::WORDS {
            return Err(CompileProblem { line: self.line, kind: CompileProblemKind::TooLong });
        }
        Ok(Place { at, count })
    }

    pub(super) fn problem<T>(&self, kind: CompileProblemKind) -> Result<T, CompileProblem> {
        Err(CompileProblem { line: self.line, kind })
    }

    /// One order, and what it is about for who reads it.
    pub(super) fn order(&mut self, order: &str, with: &[&str], about: &str) -> Done {
        let mut text = [order, if with.is_empty() { "" } else { " " }, &with.join(", ")].concat();
        if !about.is_empty() {
            text.push_str(" ; ");
            text.push_str(about);
        }
        self.orders.push(Order { line: self.line, text });
        if self.orders.len() > Self::MOST {
            return self.problem(CompileProblemKind::TooLong);
        }
        Ok(())
    }

    pub(super) fn new_label(&mut self) -> String {
        self.next_label += 1;
        ["l", &self.next_label.to_string()].concat()
    }

    pub(super) fn label(&mut self, label: &str) {
        self.orders.push(Order { line: self.line, text: [label, ":"].concat() });
    }

    /// Where a name is kept: in this function, or in the program.
    pub(super) fn place(&self, name: &str) -> Result<Place, CompileProblem> {
        let function = self.inside.as_ref().and_then(|inside| self.functions.get(inside));
        let own = function.and_then(|function| function.names.get(name));
        match own.or_else(|| self.names.get(name)) {
            Some(place) => Ok(*place),
            None => self.problem(CompileProblemKind::UnknownName(name.to_owned())),
        }
    }

    /// The same for one number, and not for a list.
    pub(super) fn cell(&self, name: &str) -> Result<String, CompileProblem> {
        let place = self.place(name)?;
        if place.count.is_some() {
            return self.problem(CompileProblemKind::Unexpected(name.to_owned()));
        }
        Ok(at(place.at))
    }
}

/// The memory in a place, as the assembler reads it.
pub(super) fn at(place: u64) -> String {
    ["[", &place.to_string(), "]"].concat()
}

/// The names that get a number here, without the ones of the functions.
fn sets(tree: &[Statement]) -> BTreeSet<(String, usize, Option<u64>)> {
    let mut found = BTreeMap::new();
    look(tree, &mut found);
    found.into_iter().map(|((name, count), line)| (name, line, count)).collect()
}

fn look(tree: &[Statement], found: &mut BTreeMap<(String, Option<u64>), usize>) {
    for statement in tree {
        let name = match &statement.kind {
            StatementKind::Set(name, _) => Some((name.clone(), None)),
            StatementKind::List(name, values) => Some((name.clone(), Some(values.len() as u64))),
            _ => None,
        };
        if let Some(name) = name {
            found.entry(name).or_insert(statement.line);
        }
        if !matches!(statement.kind, StatementKind::Function(..)) {
            statement.inside().into_iter().for_each(|inside| look(inside, found));
        }
    }
}

impl Expression {
    /// The number that it always is, for numbers with so many bits.
    pub(super) const fn known(&self) -> Option<u64> {
        if let Self::Number(number) = self { Some(*number) } else { None }
    }
}
