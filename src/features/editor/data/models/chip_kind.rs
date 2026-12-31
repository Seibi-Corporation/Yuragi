use serde::{Deserialize, Serialize};

/// A part that works with signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChipKind {
    /// Always on, always off, and a number.
    Power,
    Ground,
    Constant,
    /// On while it is pressed.
    Push,
    Clock,
    Wave,
    Buffer,
    Not,
    And,
    Nand,
    Or,
    Nor,
    Xor,
    Xnor,
    /// On when an odd number of its inputs are.
    Parity,
    /// Lets go of the line while its control is off.
    TriState,
    /// Changes at two different heights, so a trembling signal does not.
    Schmitt,
    PullUp,
    PullDown,
    /// The ones with the same name are the same line.
    Tunnel,
    /// Shows the number that goes through.
    Probe,
    /// A bus in parts, and the other way around.
    Splitter,
    Joiner,
    /// Joins two lines in the direction it is told.
    Transceiver,
    /// Takes one of several to its output, and the other way around.
    Mux,
    Demux,
    /// A number to the line with that number, and the other way around.
    Decoder,
    Encoder,
    HalfAdder,
    FullAdder,
    Adder,
    Subtractor,
    Multiplier,
    Divider,
    Comparator,
    Shifter,
    Negator,
    Extender,
    /// The part of a processor that does the sums.
    Alu,
    LatchSr,
    LatchD,
    FlipD,
    FlipT,
    FlipJk,
    FlipSr,
    Register,
    ShiftRegister,
    Counter,
    Bank,
    Ram,
    Rom,
    /// The first that came is the first that leaves.
    Fifo,
    /// The last that came is the first that leaves.
    Stack,
    /// Seven lights and a dot, one for each bit.
    Segments,
    /// A number, with one digit for each four bits.
    Digits,
    LedBar,
    Rgb,
    /// Lights in rows, that are written row by row.
    Matrix,
    /// Letters, one after another.
    TextScreen,
    /// Several small switches together.
    Dip,
    /// Sixteen keys, from 0 to F.
    Keypad,
    /// What is typed waits until somebody takes it.
    Keyboard,
    /// It sounds while its line is on.
    Buzzer,
    /// Follows a program.
    Cpu,
    /// It lets the signal through while its gate is on, or while it is off.
    Nmos,
    Pmos,
    Transmission,
    /// Takes a line to one place or to the other.
    Relay,
    /// Only what is on goes through.
    Diode,
    /// What it says is weak: anybody else wins.
    Resistor,
    Capacitor,
    Inductor,
    Battery,
    /// Only a drawing, with the lines that a person wants.
    Block,
    /// A circuit of the person, as one part.
    Own,
}
