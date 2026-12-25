//! The formulas written in a table's cells. The note keeps the formula; only
//! the drawn page shows its value.

use crate::formula::{self, Value};

/// Past this many, the rest stay as written: a total reads every row above it.
const MOST: usize = 1_000;

/// A cell without the marks that only change how it looks.
fn bare(cell: &str) -> &str {
    cell.trim_matches(['*', '_', '`', ' '])
}

fn finite(text: &str) -> Option<f64> {
    bare(text).parse().ok().filter(|n: &f64| n.is_finite())
}

/// `sum(Price)` and the like, over the rows above. Text and empty cells are
/// passed over, but a number that cannot be read (`1,200`) gives no total.
fn total(
    source: &str,
    above: &[Vec<String>],
    column: &dyn Fn(&str) -> Option<usize>,
) -> Option<String> {
    let (word, rest) = source.trim().split_once('(')?;
    let at = column(rest.strip_suffix(')')?)?;
    let mut numbers = Vec::new();
    for cell in above.iter().filter_map(|row| row.get(at)) {
        match finite(cell) {
            Some(number) => numbers.push(number),
            None if bare(cell)
                .trim_start_matches('-')
                .starts_with(|c: char| c.is_ascii_digit()) =>
            {
                return None;
            }
            None => {}
        }
    }
    let sum: f64 = numbers.iter().sum();
    let value = match word.trim().to_lowercase().as_str() {
        "sum" => Some(sum),
        "count" => Some(numbers.len() as f64),
        "avg" => (!numbers.is_empty()).then(|| sum / numbers.len() as f64),
        "min" => numbers.iter().copied().reduce(f64::min),
        "max" => numbers.iter().copied().reduce(f64::max),
        _ => None,
    };
    value.and_then(formula::number)
}

/// The value of each formula cell in `rows`, as (row, column, value). A cell
/// that cannot be worked out is left out. `head` names the columns.
pub(crate) fn work(
    head: &[String],
    rows: &[Vec<String>],
    today: &str,
) -> Vec<(usize, usize, String)> {
    let column = |name: &str| {
        let name = bare(name).to_lowercase();
        head.iter().position(|one| bare(one).to_lowercase() == name)
    };
    let mut cells = rows.to_vec();
    let mut found = Vec::new();
    for row in 0..cells.len() {
        for at in 0..cells[row].len() {
            let Some(source) = cells[row][at].strip_prefix('=') else {
                continue;
            };
            if found.len() >= MOST {
                return found;
            }
            let value = total(source, &cells[..row], &column).or_else(|| {
                let get = |name: &str| match column(name).and_then(|i| cells[row].get(i)) {
                    None => Value::Empty,
                    Some(text) if text.is_empty() => Value::Empty,
                    Some(text) => match finite(text) {
                        Some(number) => Value::Number(number),
                        None => Value::Text(bare(text).to_owned()),
                    },
                };
                formula::parse(source)
                    .ok()?
                    .value(&get, today)
                    .and_then(formula::shown)
            });
            if let Some(value) = value {
                cells[row][at].clone_from(&value);
                found.push((row, at, value));
            }
        }
    }
    found
}
