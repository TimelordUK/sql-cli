//! The TUI and the command line must answer every query the same way (P80).
//!
//! The parity harness drives the command line only. These tests carry what it
//! proves over to the service the TUI runs its queries through.

use serde::Deserialize;
use sql_cli::data::data_view::DataView;
use sql_cli::data::datatable::DataTable;
use sql_cli::data::datatable_loaders::load_csv_to_datatable;
use sql_cli::execution::{ExecutionContext, StatementExecutor};
use sql_cli::services::QueryExecutionService;
use sql_cli::sql::recursive_parser::Parser;
use std::path::Path;
use std::sync::Arc;

#[derive(Deserialize)]
struct Corpus {
    #[serde(default, rename = "case")]
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    data: String,
    sql: String,
    #[serde(default)]
    tables: Vec<String>,
}

fn load(file: &str) -> DataTable {
    let name = Path::new(file).file_stem().unwrap().to_str().unwrap();
    load_csv_to_datatable(format!("data/{file}"), name).unwrap()
}

/// Column names, then rows. Sorted, because GROUP BY promises no order.
fn contents(view: &DataView) -> Vec<String> {
    let mut rows: Vec<String> = (0..view.row_count())
        .map(|i| format!("{:?}", view.get_row(i).unwrap().values))
        .collect();
    rows.sort();
    rows.insert(0, view.column_names().join(","));
    rows
}

fn tui(table: &DataTable, sql: &str) -> Result<Vec<String>, String> {
    QueryExecutionService::new(false, false)
        .execute(sql, None, Some(table))
        .map(|r| contents(&r.dataview))
        .map_err(|e| e.to_string())
}

fn command_line(table: &DataTable, sql: &str) -> Result<Vec<String>, String> {
    let statement = Parser::new(sql)
        .parse()
        .map_err(|e| format!("Parse error: {e}"))?;
    let mut context = ExecutionContext::new(Arc::new(table.clone()));
    StatementExecutor::new()
        .execute(statement, &mut context)
        .map(|r| contents(&r.dataview))
        .map_err(|e| e.to_string())
}

#[test]
fn every_corpus_query_gives_the_same_answer_in_both() {
    let mut compared = 0;
    let mut different = Vec::new();

    for entry in std::fs::read_dir("tests/comparison/corpus").unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let corpus: Corpus = toml::from_str(&text).unwrap();
        for case in corpus.cases {
            // Extra tables are added to the query text by the harness
            if !case.tables.is_empty() || !case.data.ends_with(".csv") {
                continue;
            }
            let table = load(&case.data);
            compared += 1;
            if tui(&table, &case.sql) != command_line(&table, &case.sql) {
                different.push(case.id);
            }
        }
    }

    assert!(compared > 300, "only {compared} cases were compared");
    assert!(different.is_empty(), "different in the TUI: {different:?}");
}

/// Fixed answers, so that the test above cannot pass by both being wrong.
#[test]
fn the_tui_runs_what_used_to_work_only_on_the_command_line() {
    let table = load("null_edges.csv");
    for (rows, sql) in [
        (2, "SELECT team, COUNT(*) AS n FROM null_edges GROUP BY team HAVING COUNT(*) > 2"),
        (2, "SELECT team FROM null_edges GROUP BY team HAVING MAX(score) > 60"),
        (5, "SELECT id, ROW_NUMBER() OVER (PARTITION BY team ORDER BY id) AS rn FROM null_edges QUALIFY rn = 1"),
        (3, "SELECT id FROM null_edges WHERE team ILIKE 'ALP%'"),
        (1, "SELECT id AS k FROM null_edges ORDER BY score * -1 LIMIT 1"),
        // Worked only in the TUI before (P73)
        (7, "WITH c AS (SELECT id FROM null_edges WHERE score >= (SELECT MIN(score) + 10 FROM null_edges)) SELECT id FROM c"),
    ] {
        // The first line is the header
        assert_eq!(tui(&table, sql).map(|r| r.len() - 1), Ok(rows), "{sql}");
    }
}
