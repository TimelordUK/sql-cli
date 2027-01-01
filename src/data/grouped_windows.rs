//! Window functions in a grouped query (P26, P87).
//!
//! `SELECT team, RANK() OVER (ORDER BY SUM(score)) FROM t GROUP BY team` ranks the
//! groups, so windows run on the grouped rows. This splits such a query in two: a
//! grouped step that computes the keys and aggregates as hidden columns, and the
//! rest of the query, rewritten to read those columns. The rest then runs like any
//! ungrouped query, QUALIFY included.

use crate::data::group_by_expressions::{expressions_match, key_name};
use crate::sql::aggregates::is_aggregate_name;
use crate::sql::parser::ast::{ColumnRef, SelectItem, SelectStatement, SqlExpression};
use crate::sql::parser::walk::{map_children, visit_all};
use anyhow::{anyhow, Result};

pub struct GroupedWindows {
    /// What the grouped step selects
    pub grouped_items: Vec<SelectItem>,
    /// The statement whose SELECT list and QUALIFY read the grouped step's columns
    pub statement: SelectStatement,
}

fn is_aggregate(expr: &SqlExpression) -> bool {
    matches!(expr, SqlExpression::FunctionCall { name, .. } if is_aggregate_name(name))
}

fn any(expr: &SqlExpression, test: fn(&SqlExpression) -> bool) -> bool {
    let mut found = false;
    visit_all(expr, &mut |e| found |= test(e));
    found
}

fn has_window(expr: &SqlExpression) -> bool {
    any(expr, |e| matches!(e, SqlExpression::WindowFunction { .. }))
}

fn selected(statement: &SelectStatement) -> impl Iterator<Item = &SqlExpression> {
    statement.select_items.iter().filter_map(|item| match item {
        SelectItem::Expression { expr, .. } => Some(expr),
        _ => None,
    })
}

/// Whether a query groups its rows: by GROUP BY or HAVING, or by using an
/// aggregate, which makes the whole input one group.
pub fn is_grouped(statement: &SelectStatement) -> bool {
    statement.group_by.is_some()
        || statement.having.is_some()
        || selected(statement)
            .chain(&statement.qualify)
            .any(|expr| any(expr, is_aggregate))
}

/// Split a grouped query that uses window functions or QUALIFY. `None` if it uses
/// neither, or is not grouped.
pub fn split_grouped_windows(statement: &SelectStatement) -> Result<Option<GroupedWindows>> {
    let uses_windows = statement.qualify.is_some() || selected(statement).any(has_window);
    if !uses_windows || !is_grouped(statement) {
        return Ok(None);
    }

    let keys = statement.group_by.as_deref().unwrap_or_default();
    let mut splitter = Splitter {
        keys,
        aliases: statement
            .select_items
            .iter()
            .filter_map(|item| match item {
                SelectItem::Expression { expr, alias, .. } => Some((alias.as_str(), expr)),
                _ => None,
            })
            .collect(),
        computed: Vec::new(),
    };

    let mut select_items = Vec::new();
    for item in &statement.select_items {
        match item {
            SelectItem::Expression { expr, alias, .. } => {
                select_items.push(named(splitter.rewrite(expr.clone(), Scope::Select)?, alias));
            }
            SelectItem::Column { column, .. } => {
                let expr = SqlExpression::Column(column.clone());
                select_items.push(named(splitter.rewrite(expr, Scope::Select)?, &column.name));
            }
            SelectItem::Star { .. } | SelectItem::StarExclude { .. } if keys.is_empty() => {
                return Err(anyhow!(
                    "SELECT * needs a GROUP BY to be used with aggregates"
                ));
            }
            // In a grouped query `*` means the grouping keys
            SelectItem::Star { .. } | SelectItem::StarExclude { .. } => {
                for (i, key) in keys.iter().enumerate() {
                    let name = key_name(i, key);
                    let excluded = matches!(item, SelectItem::StarExclude { excluded_columns, .. }
                        if excluded_columns.iter().any(|c| c.eq_ignore_ascii_case(&name)));
                    if !excluded {
                        select_items.push(named(column(key_column(i)), &name));
                    }
                }
            }
        }
    }
    let qualify = match &statement.qualify {
        Some(qualify) => Some(splitter.rewrite(qualify.clone(), Scope::Qualify)?),
        None => None,
    };

    let mut grouped_items: Vec<_> = keys
        .iter()
        .enumerate()
        .map(|(i, key)| named(key.clone(), &key_column(i)))
        .collect();
    for (i, expr) in splitter.computed.into_iter().enumerate() {
        grouped_items.push(named(expr, &computed_column(i)));
    }
    // HAVING may name a SELECT alias
    if statement.having.is_some() {
        for item in &statement.select_items {
            if let SelectItem::Expression { expr, .. } = item {
                if any(expr, is_aggregate) && !has_window(expr) {
                    grouped_items.push(item.clone());
                }
            }
        }
    }

    let mut statement = statement.clone();
    statement.select_items = select_items;
    statement.qualify = qualify;
    Ok(Some(GroupedWindows {
        grouped_items,
        statement,
    }))
}

fn named(expr: SqlExpression, alias: &str) -> SelectItem {
    SelectItem::Expression {
        expr,
        alias: alias.to_string(),
        leading_comments: Vec::new(),
        trailing_comment: None,
    }
}

fn column(name: String) -> SqlExpression {
    SqlExpression::Column(ColumnRef::unquoted(name))
}

fn key_column(i: usize) -> String {
    format!("__group_key_{}", i + 1)
}

fn computed_column(i: usize) -> String {
    format!("__group_value_{}", i + 1)
}

/// Where a name is being read, which decides whether it can be a SELECT alias
#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Select,
    Qualify,
    Window,
}

struct Splitter<'a> {
    keys: &'a [SqlExpression],
    aliases: Vec<(&'a str, &'a SqlExpression)>,
    /// Expressions the grouped step computes, beside the keys
    computed: Vec<SqlExpression>,
}

impl Splitter<'_> {
    /// Rewrite an expression to read the grouped step's columns
    fn rewrite(&mut self, expr: SqlExpression, scope: Scope) -> Result<SqlExpression> {
        if let Some(i) = self.key_position(&expr) {
            return Ok(column(key_column(i)));
        }
        if is_aggregate(&expr) {
            return Ok(self.compute(expr));
        }
        match expr {
            SqlExpression::Column(name) if name.name == "*" => Ok(SqlExpression::Column(name)),
            SqlExpression::Column(name) => {
                let alias = match name.table_prefix {
                    None => self.alias(&name.name),
                    Some(_) => None,
                };
                match (alias, scope) {
                    // Read from the output, which has every alias
                    (Some(_), Scope::Qualify) => Ok(SqlExpression::Column(name)),
                    (Some(expr), Scope::Window) => self.rewrite_to_column(expr),
                    _ => Err(not_grouped(&name.name)),
                }
            }
            SqlExpression::WindowFunction {
                name,
                args,
                mut window_spec,
            } => {
                let args = args
                    .into_iter()
                    .map(|arg| self.rewrite(arg, Scope::Window))
                    .collect::<Result<_>>()?;
                for partition in &mut window_spec.partition_by {
                    *partition = self.rewrite_partition(partition)?;
                }
                for item in &mut window_spec.order_by {
                    item.expr = self.rewrite_to_column(item.expr.clone())?;
                }
                Ok(SqlExpression::WindowFunction {
                    name,
                    args,
                    window_spec,
                })
            }
            other => {
                let mut error = None;
                let rewritten = map_children(other, |child| {
                    self.rewrite(child, scope).unwrap_or_else(|e| {
                        error.get_or_insert(e);
                        SqlExpression::Null
                    })
                });
                error.map_or(Ok(rewritten), Err)
            }
        }
    }

    /// Like `rewrite`, for a place that takes only a column: a larger expression
    /// is computed by the grouped step.
    fn rewrite_to_column(&mut self, expr: SqlExpression) -> Result<SqlExpression> {
        if has_window(&expr) {
            return Err(anyhow!("A window function cannot be used inside another"));
        }
        let known = self.computed.len();
        match self.rewrite(expr.clone(), Scope::Window)? {
            column @ SqlExpression::Column(_) => Ok(column),
            _ => {
                // The whole expression is computed, so its parts are not needed
                self.computed.truncate(known);
                Ok(self.compute(expr))
            }
        }
    }

    /// PARTITION BY holds names, possibly qualified, rather than expressions
    fn rewrite_partition(&mut self, name: &str) -> Result<String> {
        let mut reference = ColumnRef::unquoted(name.to_string());
        if let Some((prefix, column)) = name.split_once('.') {
            reference = ColumnRef::unquoted(column.to_string());
            reference.table_prefix = Some(prefix.to_string());
        }
        match self.rewrite_to_column(SqlExpression::Column(reference))? {
            SqlExpression::Column(column) => Ok(column.name),
            _ => Err(not_grouped(name)),
        }
    }

    fn compute(&mut self, expr: SqlExpression) -> SqlExpression {
        let i = self
            .computed
            .iter()
            .position(|known| expressions_match(known, &expr))
            .unwrap_or_else(|| {
                self.computed.push(expr);
                self.computed.len() - 1
            });
        column(computed_column(i))
    }

    fn alias(&self, name: &str) -> Option<SqlExpression> {
        self.aliases
            .iter()
            .find(|(alias, _)| *alias == name)
            .map(|(_, expr)| (*expr).clone())
    }

    /// A column matches its key with or without the table prefix
    fn key_position(&self, expr: &SqlExpression) -> Option<usize> {
        let exact = self
            .keys
            .iter()
            .position(|key| expressions_match(key, expr));
        exact.or_else(|| {
            let SqlExpression::Column(name) = expr else {
                return None;
            };
            self.keys.iter().position(|key| match key {
                SqlExpression::Column(key) => {
                    key.name == name.name
                        && (key.table_prefix == name.table_prefix
                            || key.table_prefix.is_none()
                            || name.table_prefix.is_none())
                }
                _ => false,
            })
        })
    }
}

fn not_grouped(name: &str) -> anyhow::Error {
    anyhow!("Column '{name}' must appear in GROUP BY clause or be used in an aggregate function")
}
