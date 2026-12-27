//! SELECT aliases used in WHERE and GROUP BY.
//!
//! `SELECT amt * 2 AS dbl FROM t WHERE dbl > 10` works by putting `amt * 2` in
//! place of `dbl`. A real column of that name wins over the alias (P72), so this
//! runs in the engine, where the source table is known, and not in the
//! preprocessing pipeline. That also makes it apply in every scope: each CTE,
//! derived table and subquery is resolved against its own source.

use crate::data::datatable::DataTable;
use crate::sql::parser::ast::{SelectItem, SelectStatement, SqlExpression};
use crate::sql::parser::walk;
use std::collections::HashMap;

/// Replace aliases in WHERE and GROUP BY with what they stand for, except where
/// `source` has a column of that name.
pub fn resolve_select_aliases(
    mut statement: SelectStatement,
    source: &DataTable,
) -> SelectStatement {
    if statement.where_clause.is_none() && statement.group_by.is_none() {
        return statement;
    }

    let aliases: HashMap<String, SqlExpression> = statement
        .select_items
        .iter()
        .filter_map(|item| match item {
            SelectItem::Expression { expr, alias, .. }
                if !alias.is_empty() && source.get_column_index(alias).is_none() =>
            {
                Some((alias.clone(), expr.clone()))
            }
            _ => None,
        })
        .collect();
    if aliases.is_empty() {
        return statement;
    }

    if let Some(where_clause) = &mut statement.where_clause {
        where_clause.expr = expand(where_clause.expr.clone(), &aliases);
    }
    if let Some(group_by) = &mut statement.group_by {
        for expr in group_by {
            *expr = expand(expr.clone(), &aliases);
        }
    }
    statement
}

/// A qualified name (`t.dbl`) is never an alias. Subquery bodies are another
/// scope, which the walker leaves alone.
fn expand(expr: SqlExpression, aliases: &HashMap<String, SqlExpression>) -> SqlExpression {
    if let SqlExpression::Column(column) = &expr {
        if column.table_prefix.is_none() {
            if let Some(replacement) = aliases.get(&column.name) {
                return replacement.clone();
            }
        }
    }
    walk::map_children(expr, |child| expand(child, aliases))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::datatable::DataColumn;
    use crate::sql::parser::ast_formatter::format_expression;
    use crate::sql::recursive_parser::Parser;

    /// WHERE and GROUP BY of `sql`, resolved against a table with `columns`.
    fn resolve(sql: &str, columns: &[&str]) -> (String, String) {
        let mut table = DataTable::new("t");
        for column in columns {
            table.add_column(DataColumn::new(*column));
        }
        let statement = resolve_select_aliases(Parser::new(sql).parse().unwrap(), &table);
        let filter = statement
            .where_clause
            .map_or_else(String::new, |w| format_expression(&w.expr));
        let keys: Vec<_> = statement
            .group_by
            .unwrap_or_default()
            .iter()
            .map(format_expression)
            .collect();
        (filter, keys.join(", "))
    }

    fn filter(sql: &str) -> String {
        resolve(sql, &["a", "b"]).0
    }

    fn keys(sql: &str) -> String {
        resolve(sql, &["a", "b"]).1
    }

    #[test]
    fn an_alias_stands_for_its_expression() {
        assert_eq!(
            filter("SELECT a * 2 AS dbl FROM t WHERE dbl > 1"),
            "a * 2 > 1"
        );
        assert_eq!(filter("SELECT a AS x FROM t WHERE x = 1"), "a = 1");
        assert_eq!(keys("SELECT a % 3 AS g FROM t GROUP BY g, b"), "a % 3, b");
    }

    #[test]
    fn a_real_column_wins() {
        assert_eq!(filter("SELECT a * 2 AS a FROM t WHERE a > 1"), "a > 1");
        assert_eq!(filter("SELECT a AS b FROM t WHERE b = 1"), "b = 1");
        assert_eq!(keys("SELECT a % 3 AS a FROM t GROUP BY a"), "a");
    }

    #[test]
    fn a_qualified_name_is_not_an_alias() {
        assert_eq!(filter("SELECT a * 2 AS x FROM t WHERE t.x > 1"), "t.x > 1");
    }

    #[test]
    fn aliases_are_found_at_any_depth() {
        let select = "SELECT a * 2 AS x FROM t WHERE";
        for (condition, expected) in [
            ("b = 1 AND NOT x > 1", "b = 1 AND NOT a * 2 > 1"),
            ("ABS(x) = 1", "ABS(a * 2) = 1"),
            ("x IN (1, 2)", "a * 2 IN (1, 2)"),
            ("x BETWEEN 1 AND 2", "a * 2 BETWEEN 1 AND 2"),
            ("x.Contains('1')", "(a * 2).Contains('1')"),
            ("x IS NULL", "a * 2 IS NULL"),
        ] {
            assert_eq!(filter(&format!("{select} {condition}")), expected);
        }
    }

    #[test]
    fn a_subquery_operand_is_expanded_and_its_body_is_not() {
        let text = filter("SELECT a * 2 AS x FROM t WHERE x IN (SELECT x FROM u)");
        assert!(
            text.starts_with("a * 2 IN (") && text.contains("SELECT x"),
            "{text}"
        );
    }

    #[test]
    fn a_dotted_column_can_have_a_shorter_alias() {
        let sql = "SELECT \"name.common\" AS name FROM t WHERE name.Contains('x')";
        let (text, _) = resolve(sql, &["name.common"]);
        assert_eq!(text, "\"name.common\".Contains('x')");
    }
}
