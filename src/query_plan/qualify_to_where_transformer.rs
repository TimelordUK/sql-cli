//! QUALIFY to WHERE clause transformer
//!
//! This transformer converts QUALIFY clauses (Snowflake-style window function filtering)
//! into WHERE clauses that work with lifted window functions.
//!
//! # Problem
//!
//! Users want to filter on window function results without writing subqueries:
//! ```sql
//! SELECT region, sales_amount,
//!        ROW_NUMBER() OVER (PARTITION BY region ORDER BY sales_amount DESC) AS rn
//! FROM sales
//! QUALIFY rn <= 3  -- Cleaner than WHERE in a subquery!
//! ```
//!
//! # Solution
//!
//! The transformer works in conjunction with ExpressionLifter:
//! 1. ExpressionLifter runs first, lifting window functions to CTE
//! 2. QualifyToWhereTransformer runs second, converting QUALIFY → WHERE
//!
//! # Algorithm
//!
//! 1. Check if statement has a QUALIFY clause
//! 2. If yes, move it to WHERE clause
//! 3. If WHERE already exists, combine with AND
//! 4. Set qualify field to None
//!
//! # Example Transformation
//!
//! After ExpressionLifter:
//! ```sql
//! WITH _lifted AS (
//!     SELECT region, sales_amount,
//!            ROW_NUMBER() OVER (...) AS rn
//!     FROM sales
//! )
//! SELECT * FROM _lifted
//! QUALIFY rn <= 3
//! ```
//!
//! After QualifyToWhereTransformer:
//! ```sql
//! WITH _lifted AS (
//!     SELECT region, sales_amount,
//!            ROW_NUMBER() OVER (...) AS rn
//!     FROM sales
//! )
//! SELECT * FROM _lifted
//! WHERE rn <= 3
//! ```

use crate::query_plan::pipeline::ASTTransformer;
use crate::sql::parser::ast::{SelectStatement, SqlExpression, WhereClause};
use anyhow::Result;
use tracing::debug;

/// Transformer that converts QUALIFY clauses to WHERE clauses
pub struct QualifyToWhereTransformer;

impl QualifyToWhereTransformer {
    pub fn new() -> Self {
        Self
    }
}

impl Default for QualifyToWhereTransformer {
    fn default() -> Self {
        Self::new()
    }
}

impl ASTTransformer for QualifyToWhereTransformer {
    fn name(&self) -> &str {
        "QualifyToWhereTransformer"
    }

    fn description(&self) -> &str {
        "Converts QUALIFY clauses to WHERE clauses after window function lifting"
    }

    fn transform(&mut self, mut stmt: SelectStatement) -> Result<SelectStatement> {
        // Only process if there's a QUALIFY clause
        if stmt.qualify.is_none() {
            return Ok(stmt);
        }

        let qualify_expr = stmt.qualify.take().unwrap();

        debug!("Converting QUALIFY clause to WHERE");

        // An existing WHERE becomes the left side of an AND, whole: an OR at its
        // top must not capture the QUALIFY predicate.
        let expr = match stmt.where_clause.take() {
            Some(where_clause) => SqlExpression::BinaryOp {
                left: Box::new(where_clause.expr),
                op: "AND".to_string(),
                right: Box::new(qualify_expr),
            },
            None => qualify_expr,
        };
        stmt.where_clause = Some(WhereClause { expr });

        Ok(stmt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sql::parser::ast::ColumnRef;
    use crate::sql::recursive_parser::Parser;

    #[test]
    fn test_qualify_to_where_simple() {
        let mut stmt = SelectStatement::default();

        // Add QUALIFY: rn <= 3
        stmt.qualify = Some(SqlExpression::BinaryOp {
            left: Box::new(SqlExpression::Column(ColumnRef::unquoted("rn".to_string()))),
            op: "<=".to_string(),
            right: Box::new(SqlExpression::NumberLiteral("3".to_string())),
        });

        let mut transformer = QualifyToWhereTransformer::new();
        let result = transformer.transform(stmt).unwrap();

        // QUALIFY should be None
        assert!(result.qualify.is_none());

        // WHERE should exist
        assert!(result.where_clause.is_some());

        let where_clause = result.where_clause.unwrap();
        assert!(matches!(
            where_clause.expr,
            SqlExpression::BinaryOp { ref op, .. } if op == "<="
        ));
    }

    #[test]
    fn test_qualify_combined_with_existing_where() {
        let mut stmt = SelectStatement::default();

        // Add existing WHERE: region = 'North'
        stmt.where_clause = Some(WhereClause {
            expr: SqlExpression::BinaryOp {
                left: Box::new(SqlExpression::Column(ColumnRef::unquoted(
                    "region".to_string(),
                ))),
                op: "=".to_string(),
                right: Box::new(SqlExpression::StringLiteral("North".to_string())),
            },
        });

        // Add QUALIFY: rn <= 3
        stmt.qualify = Some(SqlExpression::BinaryOp {
            left: Box::new(SqlExpression::Column(ColumnRef::unquoted("rn".to_string()))),
            op: "<=".to_string(),
            right: Box::new(SqlExpression::NumberLiteral("3".to_string())),
        });

        let mut transformer = QualifyToWhereTransformer::new();
        let result = transformer.transform(stmt).unwrap();

        // QUALIFY should be None
        assert!(result.qualify.is_none());

        // WHERE should be the two predicates under one AND
        let where_clause = result.where_clause.unwrap();
        assert_eq!(operators(&where_clause.expr), ("=", "AND", "<="));
    }

    #[test]
    fn an_or_in_the_existing_where_stays_whole_under_the_and() {
        // `(a OR b) AND q`, not `a OR (b AND q)`.
        let stmt = Parser::new("SELECT * FROM t WHERE a = 1 OR b = 2 QUALIFY rn <= 3")
            .parse()
            .expect("query should parse");

        let result = QualifyToWhereTransformer::new().transform(stmt).unwrap();

        let where_clause = result.where_clause.unwrap();
        assert_eq!(operators(&where_clause.expr), ("OR", "AND", "<="));
    }

    /// The operators of `(_ left _) root (_ right _)`, as `(left, root, right)`.
    fn operators(expr: &SqlExpression) -> (&str, &str, &str) {
        match expr {
            SqlExpression::BinaryOp { left, op, right } => match (&**left, &**right) {
                (SqlExpression::BinaryOp { op: l, .. }, SqlExpression::BinaryOp { op: r, .. }) => {
                    (l, op, r)
                }
                other => panic!("expected two predicates, got {other:?}"),
            },
            other => panic!("expected a BinaryOp, got {other:?}"),
        }
    }
}
