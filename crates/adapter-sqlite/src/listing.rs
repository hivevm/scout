//! The filter and the page of a listed table: the condition of the rows a filter matches, and the
//! two statements that count those rows and select one page of them.

use core_app::Page;
use rusqlite::types::Value;

/// The condition of the rows a filter matches, and its parameters: the term of each field the
/// filter sets, in which `?n` stands for the field's value, joined by `AND`; `TRUE` where it sets
/// none.
///
/// It names only the fields the filter sets, so SQLite reads the index of each. A term
/// `?n IS NULL OR column = ?n` would make it read every row.
pub(crate) fn matches(fields: &[(Option<&str>, &str)]) -> (String, Vec<Value>) {
    let mut terms = Vec::new();
    let mut values = Vec::new();
    for (value, term) in fields {
        if let Some(value) = value {
            values.push(Value::Text((*value).to_owned()));
            terms.push(term.replace("?n", &format!("?{}", values.len())));
        }
    }
    if terms.is_empty() {
        terms.push("TRUE".into());
    }
    (terms.join(" AND "), values)
}

/// The two statements of a paged list and their parameters, as [`paged`] gives them.
pub(crate) struct Listing {
    /// The count of the rows the condition matches.
    pub(crate) count: String,
    /// One page of those rows, whose limit and offset are the last two of [`Listing::values`].
    pub(crate) select: String,
    /// The parameters of the condition, then the limit and the offset of the page.
    pub(crate) values: Vec<Value>,
}

impl Listing {
    /// The parameters of [`Listing::count`]: those of the condition, without the page's.
    pub(crate) fn filter_values(&self) -> &[Value] {
        &self.values[..self.values.len() - 2]
    }
}

/// The two statements of a paged list and their parameters: the count of the rows of `table` that
/// `condition` matches, and one page of their `columns` in `order`.
pub(crate) fn paged(
    table: &str,
    columns: &str,
    order: &str,
    (condition, mut values): (String, Vec<Value>),
    page: Page,
) -> Listing {
    let limit = values.len() + 1;
    let offset = values.len() + 2;
    let count = format!("SELECT COUNT(*) FROM {table} WHERE {condition}");
    let select = format!(
        "SELECT {columns} FROM {table} WHERE {condition}
         ORDER BY {order} LIMIT ?{limit} OFFSET ?{offset}"
    );
    values.extend([
        Value::Integer(i64::try_from(page.limit).unwrap_or(i64::MAX)),
        Value::Integer(i64::try_from(page.offset).unwrap_or(i64::MAX)),
    ]);
    Listing {
        count,
        select,
        values,
    }
}
