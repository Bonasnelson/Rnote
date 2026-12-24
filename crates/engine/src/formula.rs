//! The formulas of a type: `{Property}`, numbers, quoted text, arithmetic,
//! comparisons and a few functions. `types.json` is a file anyone can write, so
//! a formula's length, depth and results are bounded.

use std::cmp::Ordering;

use crate::date;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
}

const LONGEST: usize = 500;
const DEEPEST: usize = 32;
const LONGEST_TEXT: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Sign {
    Or,
    And,
    Equal,
    Unequal,
    Less,
    AtMost,
    Greater,
    AtLeast,
    Add,
    Subtract,
    Multiply,
    Divide,
}

/// The signs by how tightly they bind, loosest first.
const LEVELS: [&[(&str, Sign)]; 5] = [
    &[("or", Sign::Or)],
    &[("and", Sign::And)],
    &[
        ("=", Sign::Equal),
        ("!=", Sign::Unequal),
        ("<=", Sign::AtMost),
        (">=", Sign::AtLeast),
        ("<", Sign::Less),
        (">", Sign::Greater),
    ],
    &[("+", Sign::Add), ("-", Sign::Subtract)],
    &[("*", Sign::Multiply), ("/", Sign::Divide)],
];
const COMPARISON: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Function {
    If,
    Concat,
    Min,
    Max,
    Round,
    Days,
    Empty,
    Today,
}

/// Each with the fewest and most arguments it takes.
const FUNCTIONS: [(&str, Function, usize, usize); 8] = [
    ("if", Function::If, 3, 3),
    ("concat", Function::Concat, 1, LONGEST),
    ("min", Function::Min, 1, LONGEST),
    ("max", Function::Max, 1, LONGEST),
    ("round", Function::Round, 1, 2),
    ("days", Function::Days, 2, 2),
    ("empty", Function::Empty, 1, 1),
    ("today", Function::Today, 0, 0),
];

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Value(Value),
    Property(String),
    Word(String),
    Sign(&'static str),
}

#[derive(Debug)]
enum Expr {
    Value(Value),
    Property(String),
    Not(Box<Expr>),
    Negate(Box<Expr>),
    Join(Box<Expr>, Sign, Box<Expr>),
    Call(Function, Vec<Expr>),
}

#[derive(Debug)]
pub(crate) struct Formula(Expr);

fn tokens(source: &str) -> Result<Vec<Token>, String> {
    let mut found = Vec::new();
    let mut rest = source.trim_start();
    while let Some(first) = rest.chars().next() {
        let length = match first {
            '{' | '"' | '\'' => {
                let end = if first == '{' { '}' } else { first };
                let at = rest[1..]
                    .find(end)
                    .ok_or_else(|| format!("{first} is not closed"))?;
                let inner = rest[1..at + 1].to_owned();
                if first != '{' {
                    found.push(Token::Value(Value::Text(inner)));
                } else if inner.trim().is_empty() {
                    return Err("{} names no property".to_owned());
                } else {
                    found.push(Token::Property(inner.trim().to_owned()));
                }
                at + 2
            }
            '0'..='9' => {
                let length = rest
                    .find(|c: char| !c.is_ascii_digit() && c != '.')
                    .unwrap_or(rest.len());
                let number = rest[..length]
                    .parse()
                    .map_err(|_| format!("{:?} is not a number", &rest[..length]))?;
                found.push(Token::Value(Value::Number(number)));
                length
            }
            'a'..='z' | 'A'..='Z' => {
                let length = rest
                    .find(|c: char| !c.is_ascii_alphabetic())
                    .unwrap_or(rest.len());
                found.push(Token::Word(rest[..length].to_lowercase()));
                length
            }
            _ => {
                const SIGNS: [&str; 13] = [
                    "!=", "<=", ">=", "=", "<", ">", "+", "-", "*", "/", "(", ")", ",",
                ];
                let sign = (SIGNS.into_iter())
                    .find(|sign| rest.starts_with(sign))
                    .ok_or_else(|| format!("{first:?} is not understood"))?;
                found.push(Token::Sign(sign));
                sign.len()
            }
        };
        rest = rest[length..].trim_start();
    }
    Ok(found)
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
    depth: usize,
}

impl Parser {
    fn take(&mut self, sign: &str) -> bool {
        let found = match self.tokens.get(self.at) {
            Some(Token::Sign(found)) => *found == sign,
            Some(Token::Word(found)) => found == sign,
            _ => false,
        };
        self.at += usize::from(found);
        found
    }

    fn need(&mut self, sign: &str) -> Result<(), String> {
        self.take(sign)
            .then_some(())
            .ok_or_else(|| format!("{sign:?} is missing"))
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        (self.depth <= DEEPEST)
            .then_some(())
            .ok_or_else(|| "the formula is nested too deeply".to_owned())
    }

    fn expression(&mut self) -> Result<Expr, String> {
        self.deeper()?;
        let found = self.level(0);
        self.depth -= 1;
        found
    }

    fn level(&mut self, level: usize) -> Result<Expr, String> {
        let Some(signs) = LEVELS.get(level) else {
            return self.unary();
        };
        // `not` binds looser than a comparison and tighter than `and`.
        if level == COMPARISON && self.take("not") {
            self.deeper()?;
            let found = self.level(level);
            self.depth -= 1;
            return Ok(Expr::Not(Box::new(found?)));
        }
        let mut left = self.level(level + 1)?;
        while let Some(&(_, sign)) = signs.iter().find(|(written, _)| self.take(written)) {
            let right = self.level(level + 1)?;
            left = Expr::Join(Box::new(left), sign, Box::new(right));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.take("-") {
            self.deeper()?;
            let found = self.unary();
            self.depth -= 1;
            return Ok(Expr::Negate(Box::new(found?)));
        }
        if self.take("(") {
            let found = self.expression()?;
            self.need(")")?;
            return Ok(found);
        }
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        match token {
            Some(Token::Value(value)) => Ok(Expr::Value(value)),
            Some(Token::Property(name)) => Ok(Expr::Property(name)),
            Some(Token::Word(word)) => self.call(&word),
            _ => Err("a value is missing".to_owned()),
        }
    }

    fn call(&mut self, word: &str) -> Result<Expr, String> {
        if let "true" | "false" = word {
            return Ok(Expr::Value(Value::Bool(word == "true")));
        }
        let &(_, function, fewest, most) = (FUNCTIONS.iter())
            .find(|(name, ..)| *name == word)
            .ok_or_else(|| format!("there is no {word:?}; a property is written {{{word}}}"))?;
        let mut given = Vec::new();
        if self.take("(") {
            if !self.take(")") {
                loop {
                    given.push(self.expression()?);
                    if !self.take(",") {
                        break;
                    }
                }
                self.need(")")?;
            }
        } else if function != Function::Today {
            return Err(format!("{word} needs ( )"));
        }
        if given.len() < fewest || given.len() > most {
            return Err(format!("{word} is given the wrong number of values"));
        }
        Ok(Expr::Call(function, given))
    }
}

pub(crate) fn parse(source: &str) -> Result<Formula, String> {
    if source.len() > LONGEST {
        return Err("the formula is too long".to_owned());
    }
    let mut parser = Parser {
        tokens: tokens(source)?,
        at: 0,
        depth: 0,
    };
    let found = parser.expression()?;
    if parser.at < parser.tokens.len() {
        return Err("the formula goes on past its end".to_owned());
    }
    Ok(Formula(found))
}

fn read<'a>(expr: &'a Expr, names: &mut Vec<&'a str>) {
    match expr {
        Expr::Value(_) => {}
        Expr::Property(name) => names.push(name),
        Expr::Not(one) | Expr::Negate(one) => read(one, names),
        Expr::Join(one, _, two) => {
            read(one, names);
            read(two, names);
        }
        Expr::Call(_, given) => given.iter().for_each(|one| read(one, names)),
    }
}

/// A number without the noise of binary fractions.
pub(crate) fn number(value: f64) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    let value = if value.abs() < 1e15 {
        (value * 1e10).round() / 1e10
    } else {
        value
    };
    // Adding zero turns -0 into 0.
    Some((value + 0.0).to_string())
}

/// The value as a property shows it; `None` for no value.
pub(crate) fn shown(value: Value) -> Option<String> {
    match value {
        Value::Empty => None,
        Value::Number(value) => number(value),
        Value::Text(value) => Some(value),
        Value::Bool(value) => Some(value.to_string()),
    }
}

/// The order of two values of one kind.
fn compare(one: &Value, two: &Value) -> Option<Ordering> {
    match (one, two) {
        (Value::Number(one), Value::Number(two)) => one.partial_cmp(two),
        (Value::Text(one), Value::Text(two)) => Some(one.to_lowercase().cmp(&two.to_lowercase())),
        (Value::Bool(one), Value::Bool(two)) => Some(one.cmp(two)),
        _ => None,
    }
}

struct Given<'a> {
    get: &'a dyn Fn(&str) -> Value,
    today: &'a str,
}

impl Given<'_> {
    fn number(&self, expr: &Expr) -> Option<f64> {
        match self.value(expr)? {
            Value::Number(value) => Some(value),
            _ => None,
        }
    }

    fn truth(&self, expr: &Expr) -> Option<bool> {
        match self.value(expr)? {
            Value::Bool(value) => Some(value),
            _ => None,
        }
    }

    fn day(&self, expr: &Expr) -> Option<i64> {
        match self.value(expr)? {
            Value::Text(value) => date::days(&value),
            _ => None,
        }
    }

    /// `None` if it cannot be worked out. An empty property is a value, which
    /// only `empty` and `concat` take.
    fn value(&self, expr: &Expr) -> Option<Value> {
        Some(match expr {
            Expr::Value(value) => value.clone(),
            Expr::Property(name) => (self.get)(name),
            Expr::Not(one) => Value::Bool(!self.truth(one)?),
            Expr::Negate(one) => Value::Number(-self.number(one)?),
            Expr::Join(one, sign, two) => self.joined(one, *sign, two)?,
            Expr::Call(function, given) => self.called(*function, given)?,
        })
    }

    fn joined(&self, one: &Expr, sign: Sign, two: &Expr) -> Option<Value> {
        let arithmetic = |work: fn(f64, f64) -> f64| {
            let result = work(self.number(one)?, self.number(two)?);
            result.is_finite().then_some(Value::Number(result))
        };
        let order = || compare(&self.value(one)?, &self.value(two)?);
        Some(match sign {
            Sign::Or => Value::Bool(self.truth(one)? || self.truth(two)?),
            Sign::And => Value::Bool(self.truth(one)? && self.truth(two)?),
            Sign::Equal => Value::Bool(order()?.is_eq()),
            Sign::Unequal => Value::Bool(order()?.is_ne()),
            Sign::Less => Value::Bool(order()?.is_lt()),
            Sign::AtMost => Value::Bool(order()?.is_le()),
            Sign::Greater => Value::Bool(order()?.is_gt()),
            Sign::AtLeast => Value::Bool(order()?.is_ge()),
            Sign::Add => arithmetic(|a, b| a + b)?,
            Sign::Subtract => arithmetic(|a, b| a - b)?,
            Sign::Multiply => arithmetic(|a, b| a * b)?,
            Sign::Divide => arithmetic(|a, b| a / b)?,
        })
    }

    fn called(&self, function: Function, given: &[Expr]) -> Option<Value> {
        Some(match function {
            Function::If => {
                let chosen = if self.truth(&given[0])? { 1 } else { 2 };
                self.value(&given[chosen])?
            }
            Function::Concat => {
                let mut whole = String::new();
                for one in given {
                    whole.push_str(&shown(self.value(one)?).unwrap_or_default());
                    if whole.len() > LONGEST_TEXT {
                        return None;
                    }
                }
                Value::Text(whole)
            }
            // Empty values are passed over.
            Function::Min | Function::Max => {
                let wanted = if function == Function::Min {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
                let mut best: Option<Value> = None;
                for one in given {
                    let value = self.value(one)?;
                    if value == Value::Empty {
                        continue;
                    }
                    best = Some(match best {
                        Some(best) if compare(&value, &best)? != wanted => best,
                        _ => value,
                    });
                }
                best?
            }
            Function::Round => {
                let value = self.number(&given[0])?;
                let places = match given.get(1) {
                    Some(places) => self.number(places)?,
                    None => 0.0,
                };
                if !(0.0..=10.0).contains(&places) || places.fract() != 0.0 {
                    return None;
                }
                let scale = 10f64.powi(places as i32);
                Value::Number((value * scale).round() / scale)
            }
            Function::Days => Value::Number((self.day(&given[1])? - self.day(&given[0])?) as f64),
            Function::Empty => Value::Bool(self.value(&given[0])? == Value::Empty),
            Function::Today => {
                date::days(self.today)?;
                Value::Text(self.today.to_owned())
            }
        })
    }
}

impl Formula {
    /// The properties it reads, as written, in order.
    pub fn names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        read(&self.0, &mut names);
        names
    }

    /// Its value, with `get` answering for each property.
    pub fn value(&self, get: &dyn Fn(&str) -> Value, today: &str) -> Option<Value> {
        Given { get, today }.value(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Value, parse, shown};

    fn get(name: &str) -> Value {
        match name {
            "price" => Value::Number(2.5),
            "qty" => Value::Number(4.0),
            "Title" => Value::Text("Ab".to_owned()),
            "due" => Value::Text("2026-12-31".to_owned()),
            "done" => Value::Bool(false),
            _ => Value::Empty,
        }
    }

    fn value(source: &str) -> Option<String> {
        let formula = parse(source).unwrap();
        formula.value(&get, "2026-12-24").and_then(shown)
    }

    #[test]
    fn works_out_values() {
        for (source, wanted) in [
            ("{price} * {qty}", "10"),
            ("1 + 2 * 3 - 4 / 2", "5"),
            ("(1 + 2) * 3", "9"),
            ("-{price} - -1", "-1.5"),
            ("0.1 + 0.2", "0.3"),
            ("{price} < 3 and not {done}", "true"),
            ("{Title} = 'ab' or {missing} > 1", "true"),
            ("2 != 2", "false"),
            ("if({qty} >= 4, \"many\", \"few\")", "many"),
            (
                "concat({Title}, \"-\", {qty}, {missing}, {done})",
                "Ab-4false",
            ),
            ("min({price}, {qty}, {missing})", "2.5"),
            ("max({due}, today)", "2026-12-31"),
            ("round(10 / 3)", "3"),
            ("round(10 / 3, 2)", "3.33"),
            ("days(today, {due})", "7"),
            ("days(today(), {due})", "7"),
            ("{due} > today", "true"),
            ("if(empty({missing}), 'none', {missing})", "none"),
            ("empty({price})", "false"),
        ] {
            assert_eq!(value(source).as_deref(), Some(wanted), "{source}");
        }
    }

    #[test]
    fn gives_no_value_when_it_cannot_be_worked_out() {
        for source in [
            "{missing} + 1",
            "{missing} = 1",
            "1 / 0",
            "{Title} * 2",
            "{Title} < 2",
            "not {qty}",
            "if({qty}, 1, 2)",
            "days({Title}, today)",
            "min({missing})",
            "round(1, 99)",
            "{missing}",
        ] {
            assert_eq!(value(source), None, "{source}");
        }
        // No day is known to the call.
        assert_eq!(parse("today").unwrap().value(&get, ""), None);
    }

    #[test]
    fn refuses_what_is_not_a_formula() {
        let deep = format!("{}1{}", "(".repeat(100), ")".repeat(100));
        let long = vec!["1"; 600].join("+");
        for source in [
            "", "1 +", "(1", "1)", "{", "{}", "'a", "foo(1)", "if(1, 2)", "1 2", "a", &deep, &long,
        ] {
            assert!(parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn says_which_properties_it_reads() {
        let formula = parse("if({a} > 0, {b c}, days({a}, today))").unwrap();
        assert_eq!(formula.names(), ["a", "b c", "a"]);
    }

    #[test]
    fn a_text_cannot_grow_without_end() {
        let big = |_: &str| Value::Text("x".repeat(6000));
        let formula = parse("concat({a}, {a})").unwrap();
        assert_eq!(formula.value(&big, ""), None);
    }
}
