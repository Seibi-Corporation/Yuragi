/// What is done with two numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
    Rest,
    BitAnd,
    BitOr,
    BitXor,
    Left,
    Right,
    Equal,
    Different,
    Less,
    More,
    LessOrEqual,
    MoreOrEqual,
    And,
    Or,
}

impl Operator {
    /// From the one that waits the most to the one that goes first.
    pub(super) const LEVELS: [&'static [(&'static str, Self)]; 10] = [
        &[("||", Self::Or), ("or", Self::Or)],
        &[("&&", Self::And), ("and", Self::And)],
        &[("|", Self::BitOr)],
        &[("^", Self::BitXor)],
        &[("&", Self::BitAnd)],
        &[("==", Self::Equal), ("!=", Self::Different)],
        &[
            ("<=", Self::LessOrEqual),
            (">=", Self::MoreOrEqual),
            ("<", Self::Less),
            (">", Self::More),
        ],
        &[("<<", Self::Left), (">>", Self::Right)],
        &[("+", Self::Add), ("-", Self::Sub)],
        &[("*", Self::Mul), ("/", Self::Div), ("%", Self::Rest)],
    ];

    #[must_use]
    pub fn sign(self) -> &'static str {
        let all = Self::LEVELS.iter().flat_map(|level| level.iter());
        all.into_iter().find(|(_, one)| *one == self).map_or("", |(sign, _)| sign)
    }

    /// Its answer is yes or no.
    #[must_use]
    pub const fn is_question(self) -> bool {
        matches!(
            self,
            Self::Equal
                | Self::Different
                | Self::Less
                | Self::More
                | Self::LessOrEqual
                | Self::MoreOrEqual
                | Self::And
                | Self::Or
        )
    }
}

/// Something that gives a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Number(u64),
    Name(String),
    /// A place of a list.
    At(String, Box<Self>),
    Call(String, Vec<Self>),
    Both(Operator, Box<[Self; 2]>),
    Not(Box<Self>),
    Negative(Box<Self>),
    /// All its bits, the other way around.
    Turned(Box<Self>),
    /// What comes from outside.
    Read,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatementKind {
    Set(String, Expression),
    SetAt(String, Expression, Expression),
    List(String, Vec<Expression>),
    /// To the output, and by which port.
    Show(Expression, Option<Expression>),
    Print(String),
    If(Expression, Vec<Statement>, Vec<Statement>),
    While(Expression, Vec<Statement>),
    Repeat(Expression, Vec<Statement>),
    Function(String, Vec<String>, Vec<Statement>),
    Return(Option<Expression>),
    Do(Expression),
    Break,
    Stop,
}

/// Something that a program does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    pub line: usize,
    pub kind: StatementKind,
}

impl Statement {
    /// The ones inside of it.
    #[must_use]
    pub fn inside(&self) -> Vec<&[Self]> {
        match &self.kind {
            StatementKind::If(_, yes, no) => vec![yes, no],
            StatementKind::While(_, body)
            | StatementKind::Repeat(_, body)
            | StatementKind::Function(_, _, body) => vec![body],
            _ => Vec::new(),
        }
    }
}
