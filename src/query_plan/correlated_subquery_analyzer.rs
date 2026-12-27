//! Telling a correlated subquery from one that can run on its own.
//!
//! A correlated subquery uses a column of the query around it, so its answer
//! changes from row to row. Told by table prefix: one that no FROM or JOIN of
//! the subquery's own introduces.

use crate::sql::parser::ast::{
    CTEType, SelectItem, SelectStatement, SqlExpression, TableFunction, TableSource,
};
use crate::sql::parser::walk::visit_children_crossing;
use anyhow::{anyhow, Result};
use std::collections::{BTreeSet, HashSet};

/// Refuse a statement with a correlated subquery. Subqueries run once, up front,
/// so the outer reference would bind to the inner table's own column (P49) and
/// every row would get the same answer.
pub fn reject_correlated(statement: &SelectStatement) -> Result<()> {
    match correlated_prefixes(statement).first() {
        None => Ok(()),
        Some(prefix) => Err(anyhow!(
            "Correlated subqueries are not supported yet: a subquery refers to '{prefix}', \
             which is not in its own FROM clause"
        )),
    }
}

/// The outer names used by the subqueries of `statement`, sorted: in any clause,
/// and inside its CTEs, derived tables and UNION arms. Empty when every subquery
/// can run on its own.
///
/// A subquery within a subquery is left to the outer one's own run, unless it
/// reaches past it.
pub fn correlated_prefixes(statement: &SelectStatement) -> Vec<String> {
    let mut used = BTreeSet::new();
    for expr in expressions(statement) {
        subquery_prefixes_in(expr, &mut used);
    }
    let sources = (statement.from_source.iter()).chain(statement.joins.iter().map(|j| &j.table));
    for source in sources {
        prefixes_of_source(source, &mut HashSet::new(), &mut used);
        if let Some(query) = derived_query(source) {
            used.extend(correlated_prefixes(query));
        }
    }
    for cte in &statement.ctes {
        if let CTEType::Standard(query) = &cte.cte_type {
            used.extend(correlated_prefixes(query));
        }
    }
    for (_, other) in &statement.set_operations {
        used.extend(correlated_prefixes(other));
    }
    used.into_iter().collect()
}

fn derived_query(source: &TableSource) -> Option<&SelectStatement> {
    match source {
        TableSource::Table(_) => None,
        TableSource::DerivedTable { query, .. } => Some(query),
        TableSource::Pivot { source, .. } => derived_query(source),
    }
}

fn subquery_prefixes_in(expr: &SqlExpression, used: &mut BTreeSet<String>) {
    visit_children_crossing(
        expr,
        used,
        |used, child| subquery_prefixes_in(child, used),
        |used, nested| used.extend(outer_prefixes(nested)),
    );
}

/// Every expression a query holds directly. Plain select columns are not
/// expressions, and FROM sources are for the caller.
fn expressions(query: &SelectStatement) -> Vec<&SqlExpression> {
    let mut all = Vec::new();
    #[allow(deprecated)]
    if let Some(TableFunction::Generator { args, .. }) = &query.from_function {
        all.extend(args);
    }
    for on in query.joins.iter().flat_map(|j| &j.condition.conditions) {
        all.extend([&on.left_expr, &on.right_expr]);
    }
    for item in &query.select_items {
        if let SelectItem::Expression { expr, .. } = item {
            all.push(expr);
        }
    }
    all.extend(query.where_clause.iter().map(|w| &w.expr));
    all.extend(query.group_by.iter().flatten());
    all.extend(&query.having);
    all.extend(&query.qualify);
    all.extend(query.order_by.iter().flatten().map(|o| &o.expr));
    all
}

/// The table prefixes a query uses but does not introduce, sorted: those of an
/// enclosing query, so a non-empty answer means the query is correlated (or
/// misspells an alias).
///
/// Nested queries count too, minus what this query's own FROM and JOINs give
/// them. Only qualified references are seen: a bare name needs the tables'
/// columns to tell which query owns it. `PARTITION BY` holds plain strings and
/// is not looked at.
pub fn outer_prefixes(query: &SelectStatement) -> Vec<String> {
    let mut used = BTreeSet::new();
    let mut own = HashSet::new();

    #[allow(deprecated)]
    {
        // An alias hides the table's own name: in `FROM emp e`, `emp.dept` is
        // the `emp` of an enclosing query.
        let mut from = HashSet::new();
        from.extend(query.from_table.iter().map(|t| t.to_lowercase()));
        if let Some(TableFunction::Generator { name, .. }) = &query.from_function {
            from.insert(name.to_lowercase());
        }
        if let Some(source) = &query.from_source {
            prefixes_of_source(source, &mut from, &mut used);
        }
        own.extend(named(from, &query.from_alias));
    }
    for join in &query.joins {
        let mut joined = HashSet::new();
        prefixes_of_source(&join.table, &mut joined, &mut used);
        own.extend(named(joined, &join.alias));
    }

    for item in &query.select_items {
        match item {
            SelectItem::Column { column, .. } => used.extend(column.table_prefix.clone()),
            SelectItem::Expression { .. } => {}
            SelectItem::Star { table_prefix, .. }
            | SelectItem::StarExclude { table_prefix, .. } => {
                used.extend(table_prefix.clone());
            }
        }
    }
    for expr in expressions(query) {
        prefixes_in(expr, &mut used);
    }

    used.retain(|prefix| !own.contains(&prefix.to_lowercase()));

    // These have scopes of their own: this query's FROM does not reach them.
    for cte in &query.ctes {
        if let CTEType::Standard(inner) = &cte.cte_type {
            used.extend(outer_prefixes(inner));
        }
    }
    for (_, other) in &query.set_operations {
        used.extend(outer_prefixes(other));
    }
    used.into_iter().collect()
}

/// What a source is called: its alias if it has one, else its own `names`.
fn named(names: HashSet<String>, alias: &Option<String>) -> HashSet<String> {
    match alias {
        Some(alias) => HashSet::from([alias.to_lowercase()]),
        None => names,
    }
}

/// Prefixes used anywhere in `expr`, including by queries nested in it.
fn prefixes_in(expr: &SqlExpression, used: &mut BTreeSet<String>) {
    if let SqlExpression::Column(column) = expr {
        used.extend(column.table_prefix.clone());
    }
    visit_children_crossing(
        expr,
        used,
        |used, child| prefixes_in(child, used),
        |used, nested| used.extend(outer_prefixes(nested)),
    );
}

/// The names a FROM or JOIN source introduces, and the prefixes it uses.
fn prefixes_of_source(
    source: &TableSource,
    own: &mut HashSet<String>,
    used: &mut BTreeSet<String>,
) {
    match source {
        TableSource::Table(name) => {
            own.insert(name.to_lowercase());
        }
        TableSource::DerivedTable { query, alias } => {
            own.insert(alias.to_lowercase());
            used.extend(outer_prefixes(query));
        }
        TableSource::Pivot { source, alias, .. } => {
            own.extend(alias.iter().map(|a| a.to_lowercase()));
            prefixes_of_source(source, own, used);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sql::recursive_parser::Parser;

    #[test]
    fn outer_prefixes_are_the_ones_no_from_or_join_introduces() {
        for (sql, expected) in [
            ("SELECT 1 FROM trades x WHERE x.price > 1", vec![]),
            ("SELECT 1 FROM trades WHERE trades.price > 1", vec![]),
            ("SELECT 1 FROM trades X WHERE x.price > 1", vec![]),
            (
                "SELECT 1 FROM trades x WHERE x.symbol = t.symbol",
                vec!["t"],
            ),
            ("SELECT t.symbol FROM trades x", vec!["t"]),
            (
                "SELECT 1 FROM trades x WHERE x.price > trades.price",
                vec!["trades"],
            ),
            ("SELECT 1 FROM a JOIN b y ON a.id = b.id", vec!["b"]),
            ("SELECT t.* FROM trades x", vec!["t"]),
            (
                "SELECT 1 FROM a JOIN b y ON a.id = y.id WHERE y.n = 1",
                vec![],
            ),
            ("SELECT 1 FROM a JOIN b y ON a.id = t.id", vec!["t"]),
            ("SELECT 1 FROM (SELECT id FROM a) d WHERE d.id = 1", vec![]),
            (
                "SELECT 1 FROM a x GROUP BY x.k HAVING COUNT(*) > t.n",
                vec!["t"],
            ),
            (
                "SELECT 1 FROM a x WHERE NOT (CASE WHEN t.n = 1 THEN true ELSE false END)",
                vec!["t"],
            ),
            (
                "SELECT id FROM a x UNION ALL SELECT id FROM b WHERE b.id = t.id",
                vec!["t"],
            ),
            (
                "WITH c AS (SELECT id FROM a WHERE a.id = t.id) SELECT 1 FROM c",
                vec!["t"],
            ),
        ] {
            assert_eq!(outer_prefixes(&parse(sql)), expected, "{sql}");
        }
    }

    #[test]
    fn a_nested_query_may_use_the_names_of_the_one_around_it() {
        // `x` belongs to the middle query, `t` to neither.
        let nested = "SELECT 1 FROM a x WHERE x.n = (SELECT MAX(n) FROM b y WHERE y.k = x.k";
        assert!(outer_prefixes(&parse(&format!("{nested})"))).is_empty());
        assert_eq!(
            outer_prefixes(&parse(&format!("{nested} AND y.j = t.j)"))),
            ["t"]
        );
    }

    #[test]
    fn a_correlated_subquery_is_seen_in_every_clause() {
        let sub = "(SELECT MAX(b.n) FROM t b WHERE b.id = a.id)";
        for sql in [
            format!("SELECT {sub} AS m FROM t a"),
            format!("SELECT CASE WHEN a.n = 1 THEN COALESCE({sub}, 0) END AS m FROM t a"),
            format!("SELECT 1 FROM t a WHERE a.n = {sub}"),
            format!("SELECT 1 FROM t a WHERE a.n IN {sub}"),
            format!("SELECT 1 FROM t a WHERE a.n NOT IN {sub}"),
            format!("SELECT 1 FROM t a WHERE (a.n, 1) IN {sub}"),
            format!("SELECT 1 FROM t a WHERE NOT EXISTS {sub}"),
            format!("SELECT 1 FROM t a WHERE {sub}.Contains('x')"),
            format!("SELECT 1 FROM t a GROUP BY {sub}"),
            format!("SELECT 1 FROM t a GROUP BY a.id HAVING COUNT(*) > {sub}"),
            format!("SELECT 1 FROM t a ORDER BY {sub}"),
            format!("SELECT 1 FROM t a JOIN t c ON c.n = {sub}"),
            format!("SELECT 1 FROM t a JOIN {sub} d ON d.id = a.id"),
            format!("WITH c AS (SELECT 1 AS k FROM t a WHERE a.n = {sub}) SELECT k FROM c"),
            format!("SELECT k FROM (SELECT 1 AS k FROM t a WHERE a.n = {sub}) d"),
            format!("SELECT 1 FROM t JOIN (SELECT id FROM t a WHERE a.n = {sub}) d ON d.id = t.id"),
            format!("SELECT 1 FROM t UNION ALL SELECT 1 FROM t a WHERE a.n = {sub}"),
        ] {
            assert_eq!(correlated_prefixes(&parse(&sql)), ["a"], "{sql}");
        }
    }

    #[test]
    fn a_subquery_correlated_only_with_another_subquery_is_not_ours() {
        let sql = "SELECT 1 FROM t a WHERE a.id IN (SELECT b.id FROM t b WHERE b.n = \
                   (SELECT MAX(c.n) FROM t c WHERE c.id = b.id))";
        assert!(correlated_prefixes(&parse(sql)).is_empty());
        assert!(correlated_prefixes(&parse("SELECT a.n FROM t a WHERE zz.n = 1")).is_empty());
    }

    fn parse(sql: &str) -> SelectStatement {
        Parser::new(sql)
            .parse()
            .unwrap_or_else(|e| panic!("parse failed for {sql}: {e}"))
    }
}
