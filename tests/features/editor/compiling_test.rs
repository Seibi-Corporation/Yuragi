//! Programs in the easy language, and what the processor does with them.

use yuragi::features::editor::{
    Assembler, Chip, ChipKind, CompileProblem, CompileProblemKind as Problem, Compiled, Processor,
};

/// Everything that a program shows, until it stops.
fn run_with(text: &str, bits: u8, input: u64) -> Vec<u64> {
    let chip = Chip { is_easy: true, bits, ..Chip::new(ChipKind::Cpu) };
    let compiled = Compiled::of(text, bits).unwrap_or_else(|problem| panic!("{text}: {problem:?}"));
    let orders = compiled.assembly();
    Assembler::read(&orders).unwrap_or_else(|problem| panic!("{orders}\n{problem:?}"));
    let mut processor = Processor::new(&chip, text);
    let mut shown = Vec::new();
    for _ in 0..200_000 {
        if processor.is_halted {
            return shown;
        }
        processor.step(Some(input));
        if processor.writes {
            shown.push(processor.out);
        }
    }
    panic!("it never stops:\n{orders}");
}

fn run(text: &str) -> Vec<u64> {
    run_with(text, 8, 0)
}

fn problem(text: &str) -> CompileProblem {
    Compiled::of(text, 8).unwrap_err()
}

#[test]
fn the_sums_go_in_their_order() {
    for (sum, answer) in [
        ("2 + 3 * 4", 14),
        ("(2 + 3) * 4", 20),
        ("20 - 5 - 3", 12),
        ("17 / 5", 3),
        ("17 % 5", 2),
        ("200 + 100", 44),
        ("-1", 255),
        ("~0x0f", 0xF0),
        ("0b1010 | 5 & 4", 14),
        ("6 ^ 3", 5),
        ("1 << 3 >> 1", 4),
        ("'A'", 65),
        ("3 < 5", 1),
        ("5 <= 4", 0),
        ("5 >= 5", 1),
        ("4 > 5 || 2 == 2", 1),
        ("!(1 && 0)", 1),
        ("1 != 1 or not 0 and 3", 1),
    ] {
        assert_eq!(run(&format!("show {sum}")), [answer], "{sum}");
        // The same when nothing is known before.
        let names = ["p", "q", "r", "s"];
        let mut left = names.iter();
        let mut before = String::new();
        let mut text = String::new();
        let mut digits = String::new();
        for letter in format!("{sum} ").chars() {
            if letter.is_ascii_alphanumeric() || letter == '\'' {
                digits.push(letter);
                continue;
            }
            if digits.starts_with(|one: char| one.is_ascii_digit() || one == '\'') {
                let name = left.next().unwrap();
                before.push_str(&format!("{name} = {digits}\n"));
                text.push_str(name);
            } else {
                text.push_str(&digits);
            }
            digits.clear();
            text.push(letter);
        }
        assert_eq!(run(&format!("{before}show {text}")), [answer], "{before}{text}");
    }
}

#[test]
fn it_goes_around_and_chooses() {
    assert_eq!(run("n = 5\nwhile n > 1 { show n; n = n - 2 }"), [5, 3]);
    assert_eq!(run("repeat 3 { repeat 2 { show 7 } }"), [7; 6]);
    assert_eq!(
        run(
            "i = 0\nwhile 1 {\n  i = i + 1\n  if i == 2 { show 20 }\n  else if i == 4 { break }\n  else { show i }\n}\nshow 99"
        ),
        [1, 20, 3, 99]
    );
    assert_eq!(run("show 1\nstop\nshow 2"), [1]);
    assert_eq!(run("print \"Hola\"; show 1, 2"), [72, 111, 108, 97, 1]);
    assert_eq!(run_with("x = read\nshow x + read", 8, 21), [42]);
}

#[test]
fn the_same_program_in_spanish() {
    let text = "total = 0\nn = 1\nmientras n <= 4 {\n  si n % 2 == 0 { total = total + n }\n  sino { muestra n }\n  n = n + 1\n}\nmuestra total\nfuncion doble(x) { regresa x * 2 }\nrepite 2 { muestra doble(n) }\nalto";
    assert_eq!(run(text), [1, 3, 6, 10, 10]);
}

#[test]
fn a_list_is_put_in_order() {
    let text = "
v = [7, 3, 9, 1, 6]
n = 5
i = 0
while i < n {
    j = 0
    while j < n - 1 - i {
        if v[j] > v[j + 1] {
            t = v[j]
            v[j] = v[j + 1]
            v[j + 1] = t
        }
        j = j + 1
    }
    i = i + 1
}
i = 0
repeat n { show v[i]; i = i + 1 }
v[2] = 50
show v[2] + v[0]
";
    assert_eq!(run(text), [1, 3, 6, 7, 9, 51]);
}

#[test]
fn functions_call_each_other_and_themselves() {
    let fibonacci = "
show fib(10)
function fib(n) {
    if n < 2 { return n }
    return fib(n - 1) + fib(n - 2)
}";
    assert_eq!(run(fibonacci), [55]);
    let towers = "
moves = 0
function move(n, from, to, other) {
    if n == 0 { return }
    move(n - 1, from, other, to)
    moves = moves + 1
    move(n - 1, other, to, from)
}
move(4, 1, 3, 2)
show moves";
    assert_eq!(run(towers), [15]);
    let counts = "
function tree(n) {
    total = 1
    if n > 0 { repeat 2 { total = total + tree(n - 1) } }
    return total
}
show tree(3)
show tree(0)";
    assert_eq!(run(counts), [15, 1], "each one keeps its own count");
    assert_eq!(run("x = 1\nfunction f(x) { x = x + 1; return x }\nshow f(5)\nshow x"), [6, 1]);
    assert_eq!(
        run_with("function f(n) { if n == 0 { return 1 } return n * f(n - 1) }\nshow f(8)", 16, 0),
        [40320]
    );
}

#[test]
fn a_mistake_says_what_and_where() {
    let unexpected = |word: &str| Problem::Unexpected(word.to_owned());
    for (text, line, kind) in [
        ("x = \n", 1, unexpected("")),
        ("x = 1\ny = x +* 2", 2, unexpected("*")),
        ("show z", 1, Problem::UnknownName("z".into())),
        ("x = 1\nshow x[0]", 2, unexpected("x")),
        ("v = [1, 2]\nshow v[2]", 2, Problem::OutOfList("v".into())),
        ("v = [1]\nv = 3", 2, unexpected("v")),
        ("while 1 {\n show 1", 1, Problem::NotClosed),
        ("print \"hola", 1, Problem::NotClosed),
        ("show f(1)", 1, Problem::UnknownName("f".into())),
        ("function f(a) { }\nf(1, 2)", 2, Problem::WrongCount("f".into())),
        ("\nreturn 1", 2, unexpected("return")),
        ("break", 1, unexpected("break")),
        ("x = 3 $ 4", 1, unexpected("$")),
        ("x = 12abc", 1, unexpected("12abc")),
        ("if 1 { function f() { } }", 1, unexpected("f")),
        ("1 + 2", 1, unexpected("")),
    ] {
        assert_eq!(problem(text), CompileProblem { line, kind }, "{text}");
    }
    let deep = format!("show {}1{}", "(".repeat(5000), ")".repeat(5000));
    assert_eq!(problem(&deep).kind, Problem::TooLong);
    let many = format!("v = [{}]", vec!["1"; 300].join(", "));
    assert_eq!(problem(&many).kind, Problem::TooLong);
}

#[test]
fn every_order_knows_its_line_and_the_tree_is_a_diagram() {
    let text = "x = 2\n\nif x > 1 {\n  show x * 3\n}";
    let done = Compiled::of(text, 8).unwrap();
    assert!(done.orders.iter().all(|order| [1, 3, 4, 5].contains(&order.line)));
    assert!(done.orders.iter().any(|order| order.line == 4 && order.text.starts_with("mul")));
    let picture = done.picture();
    // The program, x =, 2, if, >, x, 1, its part, show, *, x and 3.
    assert_eq!(picture.shapes().len(), 12);
    assert_eq!(picture.connectors().len(), 11);
    for (index, one) in picture.shapes().iter().enumerate() {
        let others = &picture.shapes()[index + 1..];
        assert!(others.iter().all(|other| !one.frame.intersects(other.frame)));
    }
}
