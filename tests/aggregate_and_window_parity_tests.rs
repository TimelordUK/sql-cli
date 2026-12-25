//! Regression tests for P14, P22, P23, P32, P47 and P65 (docs/SQL_PARITY.md).
//!
//! The DuckDB corpus pins these too, but only runs in the Parity CI job. Most of
//! them returned a plausible wrong answer with no error, so they get a check
//! that runs everywhere. Expected values are DuckDB's.

use sql_cli::data::datatable::{DataColumn, DataRow, DataTable, DataValue};
use sql_cli::execution::{ExecutionContext, StatementExecutor};
use sql_cli::sql::recursive_parser::Parser;
use std::sync::Arc;

use DataValue::{Boolean, Float, Integer, Null};

/// `amount` mixes Integer and Float, as CSV inference leaves a column whose
/// decimals appear late. The largest value is an Integer and the smallest is a
/// Float, so ranking by type before value gets both MIN and MAX wrong.
fn table() -> DataTable {
    let mut table = DataTable::new("t");
    for name in ["id", "amount", "label"] {
        table.add_column(DataColumn::new(name));
    }
    let rows = [
        (1, Integer(10), Some("apple")),
        (2, Float(2.5), Some("berry")),
        (3, Null, None),
        (4, Integer(40), Some("avocado")),
        (5, Integer(40), Some("cherry")),
    ];
    for (id, amount, label) in rows {
        let label = label.map_or(Null, |s| DataValue::String(s.to_string()));
        table
            .add_row(DataRow::new(vec![Integer(id), amount, label]))
            .unwrap();
    }
    table
}

fn run(sql: &str) -> Result<Vec<Vec<DataValue>>, String> {
    let statement = Parser::new(sql).parse()?;
    let mut context = ExecutionContext::new(Arc::new(table()));
    let result = StatementExecutor::new()
        .execute(statement, &mut context)
        .map_err(|e| e.to_string())?;
    let view = result.dataview;
    Ok((0..view.row_count())
        .map(|i| view.get_row(i).unwrap().values)
        .collect())
}

/// The single selected column, in id order.
fn column(select: &str) -> Vec<DataValue> {
    let sql = format!("SELECT {select} AS v FROM t ORDER BY id");
    run(&sql)
        .unwrap_or_else(|e| panic!("{sql}: {e}"))
        .into_iter()
        .map(|mut row| row.remove(0))
        .collect()
}

#[test]
fn min_max_rank_by_value_not_by_type() {
    assert_eq!(
        run("SELECT MIN(amount) AS lo, MAX(amount) AS hi FROM t").unwrap(),
        [[Float(2.5), Integer(40)]]
    );
    // The grouped path accumulates separately from the ungrouped one.
    assert_eq!(
        run("SELECT id > 0 AS g, MIN(amount) AS lo, MAX(amount) AS hi FROM t GROUP BY id > 0")
            .unwrap(),
        [[Boolean(true), Float(2.5), Integer(40)]]
    );
    // An expression argument takes the window registry, not the column path.
    assert_eq!(
        column("MAX(amount * 1) OVER ()"),
        vec![Integer(40); 5],
        "window MAX over an expression"
    );
}

#[test]
fn ungrouped_aggregate_over_nothing_is_one_row() {
    assert_eq!(
        run(
            "SELECT COUNT(*) AS n, 'x' AS k, SUM(amount) AS s, MIN(amount) AS lo, \
             COALESCE(SUM(amount), 0) AS z FROM t WHERE id > 99"
        )
        .unwrap(),
        [[
            Integer(0),
            DataValue::String("x".to_string()),
            Null,
            Null,
            Integer(0)
        ]]
    );
}

#[test]
fn no_rows_means_no_groups_and_no_window_rows() {
    // Controls: these were right before P14 and must not gain a row.
    for sql in [
        "SELECT label, COUNT(*) AS n FROM t WHERE id > 99 GROUP BY label",
        "SELECT MAX(amount) OVER () AS v FROM t WHERE id > 99",
        "SELECT id FROM t WHERE id > 99",
    ] {
        assert!(run(sql).unwrap().is_empty(), "{sql}");
    }
}

#[test]
fn lag_and_lead_default_applies_only_outside_the_partition() {
    // Row 4's predecessor exists and is NULL, so it stays NULL.
    assert_eq!(
        column("LAG(amount, 1, -1) OVER (ORDER BY id)"),
        [Integer(-1), Integer(10), Float(2.5), Null, Integer(40)]
    );
    // The default is evaluated for the current row, not fixed.
    assert_eq!(
        column("LEAD(id, 2, id * 100) OVER (ORDER BY id)"),
        [3, 4, 5, 400, 500].map(Integer)
    );
    assert_eq!(
        column("LAG(id, -1, 0) OVER (ORDER BY id)"),
        [2, 3, 4, 5, 0].map(Integer),
        "a negative offset looks the other way"
    );
}

#[test]
fn distribution_functions() {
    assert_eq!(
        column("NTILE(3) OVER (ORDER BY id)"),
        [1, 1, 2, 2, 3].map(Integer)
    );
    assert_eq!(
        column("NTILE(9) OVER (ORDER BY id)"),
        [1, 2, 3, 4, 5].map(Integer)
    );
    // Ascending with NULLs last: 2.5, 10, 40, 40, NULL. The 40s are peers.
    assert_eq!(
        column("PERCENT_RANK() OVER (ORDER BY amount)"),
        [0.25, 0.0, 1.0, 0.5, 0.5].map(Float)
    );
    assert_eq!(
        column("CUME_DIST() OVER (ORDER BY amount)"),
        [0.4, 0.2, 1.0, 0.8, 0.8].map(Float)
    );
    assert_eq!(
        column("PERCENT_RANK() OVER (PARTITION BY id)"),
        vec![Float(0.0); 5],
        "a lone row must not divide by zero"
    );
}

#[test]
fn nth_value_counts_within_the_frame() {
    assert_eq!(
        column("NTH_VALUE(id, 2) OVER (ORDER BY id)"),
        [Null, Integer(2), Integer(2), Integer(2), Integer(2)]
    );
    assert_eq!(
        column("NTH_VALUE(id, 2) OVER (ORDER BY id ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING)"),
        [2, 2, 3, 4, 5].map(Integer)
    );
    assert_eq!(column("NTH_VALUE(id, 0) OVER (ORDER BY id)"), vec![Null; 5]);
}

#[test]
fn window_functions_without_a_column_fast_path_are_still_evaluated() {
    assert_eq!(
        column("SUM(id * 2) OVER (ORDER BY id)"),
        [2, 6, 12, 20, 30].map(Integer)
    );
    assert_eq!(
        column("COUNT(amount * 2) OVER (ORDER BY id)"),
        [1, 2, 2, 3, 4].map(Integer),
        "COUNT(expr) skips NULLs; it is not COUNT(*)"
    );
    assert_eq!(
        column("MOVING_AVG(id, 2) OVER (ORDER BY id)"),
        [1.0, 1.5, 2.5, 3.5, 4.5].map(Float)
    );
}

#[test]
fn an_unusable_window_function_is_an_error_not_nulls() {
    for call in ["NOSUCH(id)", "NTILE(0)", "NTILE()", "LAG()"] {
        let sql = format!("SELECT {call} OVER (ORDER BY id) AS v FROM t");
        assert!(run(&sql).is_err(), "{sql} should fail");
    }
}

#[test]
fn not_like_and_not_between_parse_and_keep_null_unknown() {
    let ids = |predicate: &str| -> Vec<DataValue> {
        run(&format!("SELECT id FROM t WHERE {predicate} ORDER BY id"))
            .unwrap_or_else(|e| panic!("{predicate}: {e}"))
            .into_iter()
            .map(|mut row| row.remove(0))
            .collect()
    };
    // Row 3 is NULL in both columns and must not be selected.
    assert_eq!(ids("label NOT LIKE 'a%'"), [2, 5].map(Integer));
    assert_eq!(ids("amount NOT BETWEEN 5 AND 20"), [2, 4, 5].map(Integer));
    assert_eq!(
        ids("id > 2 AND label NOT LIKE 'a%' OR id = 1"),
        [1, 5].map(Integer),
        "NOT LIKE binds tighter than AND / OR"
    );
    assert_eq!(
        column("label NOT LIKE 'a%'"),
        [
            Boolean(false),
            Boolean(true),
            Null,
            Boolean(false),
            Boolean(true)
        ]
    );
}
