//! Regression tests for P60 and P66 (docs/SQL_PARITY.md): a grouped query
//! outputs exactly its SELECT list, and an unknown column is an error.
//!
//! The corpus matches columns by name, so it cannot see column order.

use sql_cli::data::datatable::{DataColumn, DataRow, DataTable, DataValue};
use sql_cli::execution::{ExecutionContext, StatementExecutor};
use sql_cli::sql::recursive_parser::Parser;
use std::sync::Arc;

/// Three teams of sizes 2, 2 and 1, with maximum scores 30, 40 and 5.
fn table() -> DataTable {
    let mut table = DataTable::new("t");
    for name in ["id", "team", "score"] {
        table.add_column(DataColumn::new(name));
    }
    for (id, team, score) in [
        (1, "a", 10),
        (2, "a", 30),
        (3, "b", 40),
        (4, "b", 20),
        (5, "c", 5),
    ] {
        table
            .add_row(DataRow::new(vec![
                DataValue::Integer(id),
                DataValue::String(team.to_string()),
                DataValue::Integer(score),
            ]))
            .unwrap();
    }
    table
}

/// Column names, then each row as comma-joined text.
fn run(sql: &str) -> Result<(String, Vec<String>), String> {
    let statement = Parser::new(sql).parse()?;
    let mut context = ExecutionContext::new(Arc::new(table()));
    let view = StatementExecutor::new()
        .execute(statement, &mut context)
        .map_err(|e| e.to_string())?
        .dataview;
    let rows = (0..view.row_count())
        .map(|i| {
            let values = view.get_row(i).unwrap().values;
            values
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect();
    Ok((view.column_names().join(","), rows))
}

fn check(sql: &str, columns: &str, rows: &[&str]) {
    let (actual_columns, actual_rows) = run(sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
    assert_eq!(actual_columns, columns, "{sql}");
    assert_eq!(actual_rows, rows, "{sql}");
}

#[test]
fn output_is_the_select_list_in_select_order() {
    check(
        "SELECT MAX(score) AS hi, team FROM t GROUP BY team ORDER BY team",
        "hi,team",
        &["30,a", "40,b", "5,c"],
    );
    check(
        "SELECT team, team AS again, COUNT(*) AS n FROM t GROUP BY team ORDER BY team",
        "team,again,n",
        &["a,a,2", "b,b,2", "c,c,1"],
    );
    check(
        "SELECT * FROM t GROUP BY team ORDER BY team",
        "team",
        &["a", "b", "c"],
    );
}

#[test]
fn an_unselected_key_is_usable_but_not_output() {
    check(
        "SELECT MAX(score) AS hi FROM t GROUP BY team ORDER BY team DESC",
        "hi",
        &["5", "40", "30"],
    );
    check(
        "SELECT MAX(score) AS hi FROM t GROUP BY team HAVING team = 'b'",
        "hi",
        &["40"],
    );
    check(
        "SELECT MAX(score) AS hi FROM t GROUP BY team HAVING COUNT(*) > 1 ORDER BY COUNT(*), team",
        "hi",
        &["30", "40"],
    );
}

#[test]
fn ordinals_and_distinct_see_the_select_list() {
    check(
        "SELECT MAX(score) AS hi, team FROM t GROUP BY team ORDER BY 1",
        "hi,team",
        &["5,c", "30,a", "40,b"],
    );
    check(
        "SELECT DISTINCT COUNT(*) AS n FROM t GROUP BY team ORDER BY n",
        "n",
        &["1", "2"],
    );
}

#[test]
fn a_renamed_key_still_answers_to_its_own_name() {
    check(
        "SELECT team AS k, MAX(score) AS hi FROM t GROUP BY team HAVING team <> 'c' ORDER BY team",
        "k,hi",
        &["a,30", "b,40"],
    );
    // An expression over a key beside HAVING used to be an internal error.
    check(
        "SELECT UPPER(team) AS u, COUNT(*) AS n FROM t GROUP BY team HAVING n > 1 ORDER BY u",
        "u,n",
        &["A,2", "B,2"],
    );
}

#[test]
fn an_unknown_column_is_an_error() {
    for sql in [
        "SELECT COUNT(*) AS n FROM t GROUP BY nosuch",
        "SELECT COUNT(*) AS n FROM t WHERE id > 99 GROUP BY nosuch",
        "SELECT COUNT(*) AS n FROM t GROUP BY UPPER(nosuch)",
        "SELECT team, SUM(nosuch) AS s FROM t GROUP BY team",
        "SELECT team, SUM(CASE WHEN id > 99 THEN nosuch ELSE 1 END) AS s FROM t GROUP BY team",
    ] {
        let error = run(sql).expect_err(sql);
        assert!(error.contains("nosuch"), "{sql}: {error}");
    }
}
