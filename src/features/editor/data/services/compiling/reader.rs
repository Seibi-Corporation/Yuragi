use super::tree::{Expression, Operator, Statement, StatementKind as Kind};
use super::words::{Word, WordKind};
use super::{CompileProblem, CompileProblemKind};

type Found<T> = Result<T, CompileProblem>;

/// How many things can be one inside of another.
const DEEPEST: usize = 64;

/// Makes the tree of a program from its words.
pub struct Reader<'a> {
    words: &'a [Word],
    next: usize,
    depth: usize,
}

impl<'a> Reader<'a> {
    pub fn read(words: &'a [Word]) -> Found<Vec<Statement>> {
        let mut reader = Self { words, next: 0, depth: 0 };
        let mut all = Vec::new();
        while reader.skip_ends() {
            all.push(reader.statement()?);
            reader.end()?;
        }
        Ok(all)
    }

    fn now(&self) -> Option<&'a WordKind> {
        self.words.get(self.next).map(|word| &word.kind)
    }

    fn line(&self) -> usize {
        let word = self.words.get(self.next).or(self.words.last());
        word.map_or(1, |word| word.line)
    }

    /// Says if there is something after the empty lines.
    fn skip_ends(&mut self) -> bool {
        while self.now() == Some(&WordKind::End) {
            self.next += 1;
        }
        self.now().is_some()
    }

    fn problem<T>(&self, kind: CompileProblemKind) -> Found<T> {
        Err(CompileProblem { line: self.line(), kind })
    }

    fn unexpected<T>(&self) -> Found<T> {
        let said = self.words.get(self.next).map(|word| word.text.clone()).unwrap_or_default();
        self.problem(CompileProblemKind::Unexpected(said))
    }

    /// Takes a sign, or a word of the language, when it is the next one.
    fn takes(&mut self, wanted: &str) -> bool {
        let is_it =
            matches!(self.now(), Some(WordKind::Sign(one) | WordKind::Key(one)) if *one == wanted);
        self.next += usize::from(is_it);
        is_it
    }

    fn needs(&mut self, wanted: &str) -> Found<()> {
        if self.takes(wanted) { Ok(()) } else { self.unexpected() }
    }

    fn name(&mut self) -> Found<String> {
        let Some(WordKind::Name(name)) = self.now() else { return self.unexpected() };
        self.next += 1;
        Ok(name.clone())
    }

    /// Something ends with its line, or where a part closes.
    fn end(&self) -> Found<()> {
        let before = self.next.checked_sub(1).and_then(|at| self.words.get(at));
        if before.is_some_and(|word| word.kind == WordKind::Sign("}")) {
            return Ok(());
        }
        match self.now() {
            None | Some(WordKind::End | WordKind::Sign("}")) => Ok(()),
            _ => self.unexpected(),
        }
    }

    fn deeper<T>(&mut self, read: impl FnOnce(&mut Self) -> Found<T>) -> Found<T> {
        if self.depth >= DEEPEST {
            return self.problem(CompileProblemKind::TooLong);
        }
        self.depth += 1;
        let found = read(self);
        self.depth -= 1;
        found
    }

    fn block(&mut self) -> Found<Vec<Statement>> {
        let line = self.line();
        self.skip_ends();
        self.needs("{")?;
        self.deeper(|reader| {
            let mut all = Vec::new();
            loop {
                if !reader.skip_ends() {
                    return Err(CompileProblem { line, kind: CompileProblemKind::NotClosed });
                }
                if reader.takes("}") {
                    return Ok(all);
                }
                all.push(reader.statement()?);
                reader.end()?;
            }
        })
    }

    fn statement(&mut self) -> Found<Statement> {
        let line = self.line();
        let kind = self.statement_kind()?;
        Ok(Statement { line, kind })
    }

    fn statement_kind(&mut self) -> Found<Kind> {
        let Some(WordKind::Key(key)) = self.now() else { return self.set_or_do() };
        self.next += 1;
        Ok(match *key {
            "if" => {
                let question = self.expression()?;
                let yes = self.block()?;
                Kind::If(question, yes, self.otherwise()?)
            }
            "while" => Kind::While(self.expression()?, self.block()?),
            "repeat" => Kind::Repeat(self.expression()?, self.block()?),
            "function" => {
                let name = self.name()?;
                self.needs("(")?;
                let parts = self.list(")", Self::name)?;
                Kind::Function(name, parts, self.block()?)
            }
            "show" => {
                let value = self.expression()?;
                let port = if self.takes(",") { Some(self.expression()?) } else { None };
                Kind::Show(value, port)
            }
            "print" => {
                let Some(WordKind::Text(text)) = self.now() else { return self.unexpected() };
                self.next += 1;
                Kind::Print(text.clone())
            }
            "return" => {
                Kind::Return(if self.end().is_ok() { None } else { Some(self.expression()?) })
            }
            "break" => Kind::Break,
            "stop" => Kind::Stop,
            _ => {
                self.next -= 1;
                return self.set_or_do();
            }
        })
    }

    /// The other part of an if, that can be in the next line.
    fn otherwise(&mut self) -> Found<Vec<Statement>> {
        let before = self.next;
        self.skip_ends();
        if !self.takes("else") {
            self.next = before;
            return Ok(Vec::new());
        }
        let line = self.line();
        if self.takes("if") {
            self.next -= 1;
            let kind = self.deeper(Self::statement_kind)?;
            return Ok(vec![Statement { line, kind }]);
        }
        self.block()
    }

    fn set_or_do(&mut self) -> Found<Kind> {
        let value = self.expression()?;
        if !self.takes("=") {
            let is_call = matches!(value, Expression::Call(..));
            return if is_call { Ok(Kind::Do(value)) } else { self.unexpected() };
        }
        match value {
            Expression::Name(name) if self.takes("[") => {
                Ok(Kind::List(name, self.list("]", Self::expression)?))
            }
            Expression::Name(name) => Ok(Kind::Set(name, self.expression()?)),
            Expression::At(name, place) => Ok(Kind::SetAt(name, *place, self.expression()?)),
            _ => self.unexpected(),
        }
    }

    /// Things between commas, until the sign that closes them.
    fn list<T>(&mut self, close: &str, one: impl Fn(&mut Self) -> Found<T>) -> Found<Vec<T>> {
        let mut all = Vec::new();
        self.skip_ends();
        while !self.takes(close) {
            if !all.is_empty() {
                self.needs(",")?;
                self.skip_ends();
            }
            all.push(one(self)?);
            self.skip_ends();
        }
        Ok(all)
    }

    fn expression(&mut self) -> Found<Expression> {
        self.deeper(|reader| reader.level(0))
    }

    fn level(&mut self, level: usize) -> Found<Expression> {
        let Some(signs) = Operator::LEVELS.get(level) else { return self.one() };
        let mut left = self.level(level + 1)?;
        while let Some((_, operator)) = signs.iter().find(|(sign, _)| self.takes(sign)) {
            let right = self.level(level + 1)?;
            left = Expression::Both(*operator, Box::new([left, right]));
        }
        Ok(left)
    }

    fn one(&mut self) -> Found<Expression> {
        if self.takes("(") {
            let inside = self.expression()?;
            self.needs(")")?;
            return Ok(inside);
        }
        type Make = fn(Box<Expression>) -> Expression;
        let turns: [(&str, Make); 4] = [
            ("-", Expression::Negative),
            ("~", Expression::Turned),
            ("!", Expression::Not),
            ("not", Expression::Not),
        ];
        for (sign, make) in turns {
            if self.takes(sign) {
                return Ok(make(Box::new(self.deeper(Self::one)?)));
            }
        }
        if self.takes("read") {
            return Ok(Expression::Read);
        }
        if let Some(WordKind::Number(number)) = self.now() {
            self.next += 1;
            return Ok(Expression::Number(*number));
        }
        let name = self.name()?;
        if self.takes("(") {
            return Ok(Expression::Call(name, self.list(")", Self::expression)?));
        }
        if self.takes("[") {
            let place = self.expression()?;
            self.needs("]")?;
            return Ok(Expression::At(name, Box::new(place)));
        }
        Ok(Expression::Name(name))
    }
}
