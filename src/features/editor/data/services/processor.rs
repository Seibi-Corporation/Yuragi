use std::sync::Arc;

use super::super::models::{Chip, ShiftWay, Signal};
use super::arithmetic::Arithmetic;
use super::assembler::{Assembler, Instruction, Operand, Operation, Sum, When};
use super::compiling::Compiled;

/// A processor that does one line of its program each time its clock goes up.
#[derive(Debug, Clone, PartialEq)]
pub struct Processor {
    /// Nothing when it was not understood.
    program: Option<Arc<Vec<Instruction>>>,
    bits: u8,
    pub registers: [u64; 4],
    memory: Vec<u64>,
    stack: Vec<u64>,
    /// The number of the next line.
    next: usize,
    is_zero: bool,
    is_carried: bool,
    pub out: u64,
    pub port: u64,
    /// It has just written something.
    pub writes: bool,
    pub is_halted: bool,
}

impl Processor {
    const WORDS: usize = 256;

    #[must_use]
    pub fn new(chip: &Chip, code: &str) -> Self {
        let orders = if chip.is_easy {
            Compiled::of(code, chip.bits).ok().map(|done| done.assembly())
        } else {
            Some(code.to_owned())
        };
        let program = orders.and_then(|orders| Assembler::read(&orders).ok());
        Self::with(program.map(Arc::new), chip.bits)
    }

    fn with(program: Option<Arc<Vec<Instruction>>>, bits: u8) -> Self {
        Self {
            program,
            bits,
            registers: [0; 4],
            memory: vec![0; Self::WORDS],
            stack: Vec::new(),
            next: 0,
            is_zero: false,
            is_carried: false,
            out: 0,
            port: 0,
            writes: false,
            is_halted: false,
        }
    }

    /// Everything as in the first moment.
    pub fn restart(&mut self) {
        *self = Self::with(self.program.clone(), self.bits);
    }

    #[must_use]
    pub const fn is_understood(&self) -> bool {
        self.program.is_some()
    }

    /// What it is going to do.
    #[must_use]
    pub fn next(&self) -> Option<&Instruction> {
        self.program.as_ref()?.get(self.next)
    }

    /// One line. `input` is what comes from outside, when it is known.
    pub fn step(&mut self, input: Option<u64>) {
        self.writes = false;
        if self.is_halted {
            return;
        }
        let Some(program) = self.program.clone() else { return };
        // After the last line there is nothing else to do.
        let Some(line) = program.get(self.next) else {
            self.is_halted = true;
            return;
        };
        self.next += 1;
        let first = line.operands.first().copied();
        let read = |index: usize| line.operands.get(index).map_or(0, |one| self.read(*one));
        let (a, b) = (read(0), read(1));
        match line.operation {
            Operation::Mov => self.write(first, b),
            Operation::Sum(sum) => self.sum(sum, first, a, b),
            Operation::Cmp => self.sum(Sum::Sub, None, a, b),
            Operation::Inc => self.sum(Sum::Add, first, a, 1),
            Operation::Dec => self.sum(Sum::Sub, first, a, 1),
            Operation::Not => self.sum(Sum::Xor, first, a, u64::MAX),
            Operation::Jump(when) => {
                let is_taken = match when {
                    When::Always => true,
                    When::Zero => self.is_zero,
                    When::NotZero => !self.is_zero,
                    When::Carry => self.is_carried,
                    When::NoCarry => !self.is_carried,
                };
                if is_taken {
                    self.go_to(a);
                }
            }
            Operation::Call => {
                self.push(self.next as u64);
                self.go_to(a);
            }
            Operation::Ret => match self.stack.pop() {
                Some(place) => self.go_to(place),
                None => self.is_halted = true,
            },
            Operation::Push => self.push(a),
            Operation::Pop => {
                let value = self.stack.pop().unwrap_or_default();
                self.write(first, value);
            }
            Operation::In => self.write(first, input.unwrap_or_default()),
            Operation::Out => {
                self.out = a;
                self.port = b & Signal::mask(Chip::PORT_BITS);
                self.writes = true;
            }
            Operation::Nop => {}
            Operation::Hlt => self.is_halted = true,
        }
    }

    fn go_to(&mut self, place: u64) {
        self.next = usize::try_from(place).unwrap_or(usize::MAX);
    }

    /// The oldest one is lost when there is no room.
    fn push(&mut self, value: u64) {
        if self.stack.len() == Self::WORDS {
            self.stack.remove(0);
        }
        self.stack.push(value);
    }

    /// An address goes around, as in a real one.
    fn place(&self, operand: Operand) -> usize {
        let address = match operand {
            Operand::AtRegister(index) => self.registers[index],
            Operand::At(address) => address,
            _ => 0,
        };
        (address % Self::WORDS as u64) as usize
    }

    fn read(&self, operand: Operand) -> u64 {
        match operand {
            Operand::Register(index) => self.registers[index],
            // A place of the program can be larger than the numbers it uses.
            Operand::Number(number) => number,
            Operand::At(_) | Operand::AtRegister(_) => self.memory[self.place(operand)],
        }
    }

    fn write(&mut self, operand: Option<Operand>, value: u64) {
        let value = value & Signal::mask(self.bits);
        match operand {
            Some(Operand::Register(index)) => self.registers[index] = value,
            Some(place @ (Operand::At(_) | Operand::AtRegister(_))) => {
                let place = self.place(place);
                self.memory[place] = value;
            }
            Some(Operand::Number(_)) | None => {}
        }
    }

    fn sum(&mut self, sum: Sum, to: Option<Operand>, a: u64, b: u64) {
        let mask = Signal::mask(self.bits);
        let (a, b) = (a & mask, b & mask);
        let [value, carried] = match sum {
            Sum::Mul => {
                let all = a.wrapping_mul(b);
                [all & mask, u64::from(all > mask)]
            }
            // Zero does not fit any number of times: all the bits on, and it
            // says that something went wrong.
            Sum::Div => a.checked_div(b).map_or([mask, 1], |value| [value, 0]),
            Sum::Shl => [Arithmetic::shift(ShiftWay::Left, a, b, self.bits), 0],
            Sum::Shr => [Arithmetic::shift(ShiftWay::Right, a, b, self.bits), 0],
            Sum::And => [a & b, 0],
            Sum::Or => [a | b, 0],
            Sum::Xor => [a ^ b, 0],
            Sum::Add => Arithmetic::add(a, b, 0, self.bits),
            Sum::Sub => Arithmetic::subtract(a, b, 0, self.bits),
        };
        self.is_zero = value == 0;
        self.is_carried = carried != 0;
        self.write(to, value);
    }
}
