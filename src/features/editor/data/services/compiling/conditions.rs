use super::tree::{Expression, Operator};
use super::writer::{Done, Writer};

/// The questions of a program.
impl Writer {
    /// Goes to a label when the answer is this one, and goes on when it is not.
    pub(super) fn jump(&mut self, question: &Expression, label: &str, when: bool) -> Done {
        let question = self.folded(question);
        match &question {
            Expression::Number(number) => {
                if (*number != 0) == when {
                    self.order("jmp", &[label], "")
                } else {
                    Ok(())
                }
            }
            Expression::Not(inside) => self.jump(inside, label, !when),
            Expression::Both(operator @ (Operator::And | Operator::Or), both) => {
                // The second one is only asked when it can change the answer.
                if (*operator == Operator::Or) == when {
                    self.jump(&both[0], label, when)?;
                    return self.jump(&both[1], label, when);
                }
                let after = self.new_label();
                self.jump(&both[0], &after, !when)?;
                self.jump(&both[1], label, when)?;
                self.label(&after);
                Ok(())
            }
            Expression::Both(operator, both) if operator.is_question() => {
                let (is_turned, yes, no) = match operator {
                    Operator::Equal => (false, "jz", "jnz"),
                    Operator::Different => (false, "jnz", "jz"),
                    Operator::Less => (false, "jc", "jnc"),
                    Operator::MoreOrEqual => (false, "jnc", "jc"),
                    Operator::More => (true, "jc", "jnc"),
                    _ => (true, "jnc", "jc"),
                };
                let [a, b] = self.both(&both[0], &both[1])?;
                let order = if is_turned { [&b, &a] } else { [&a, &b] };
                self.order("cmp", &[order[0], order[1]], operator.sign())?;
                self.order(if when { yes } else { no }, &[label], "")
            }
            other => {
                self.value(other)?;
                self.order("cmp", &["a", "0"], "")?;
                self.order(if when { "jnz" } else { "jz" }, &[label], "")
            }
        }
    }

    /// The answer as a number: one for yes, and zero for no.
    pub(super) fn answer(&mut self, question: &Expression) -> Done {
        let (no, end) = (self.new_label(), self.new_label());
        self.jump(question, &no, false)?;
        self.order("mov", &["a", "1"], "")?;
        self.order("jmp", &[&end], "")?;
        self.label(&no);
        self.order("mov", &["a", "0"], "")?;
        self.label(&end);
        Ok(())
    }
}
