use sql_cli::data::arithmetic_evaluator::ArithmeticEvaluator;
use sql_cli::datatable::{DataColumn, DataRow, DataTable, DataValue};
use sql_cli::recursive_parser::Parser;

fn create_test_table() -> DataTable {
    let mut table = DataTable::new("test");
    table.add_column(DataColumn::new("id"));
    table.add_column(DataColumn::new("book"));

    // Add test data
    // Row 0: "derivatives" - no space
    table
        .add_row(DataRow::new(vec![
            DataValue::Integer(1),
            DataValue::String("derivatives".to_string()),
        ]))
        .unwrap();

    // Row 1: "equity trading" - space at position 6
    table
        .add_row(DataRow::new(vec![
            DataValue::Integer(2),
            DataValue::String("equity trading".to_string()),
        ]))
        .unwrap();

    // Row 2: " leading" - space at position 0
    table
        .add_row(DataRow::new(vec![
            DataValue::Integer(3),
            DataValue::String(" leading".to_string()),
        ]))
        .unwrap();

    // Row 3: "trailing " - space at position 8
    table
        .add_row(DataRow::new(vec![
            DataValue::Integer(4),
            DataValue::String("trailing ".to_string()),
        ]))
        .unwrap();

    // Row 4: "FX" - no space
    table
        .add_row(DataRow::new(vec![
            DataValue::Integer(5),
            DataValue::String("FX".to_string()),
        ]))
        .unwrap();

    table
}

#[test]
fn test_indexof_space_at_zero() {
    let table = create_test_table();
    let mut evaluator = ArithmeticEvaluator::new(&table);

    // Test IndexOf(' ') = 0 - should only match strings with space at position 0
    let mut parser = Parser::new("SELECT * FROM test WHERE book.IndexOf(' ') = 0");
    let statement = parser.parse().expect("Failed to parse");
    let where_clause = statement.where_clause.expect("Expected WHERE clause");

    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 0)
        .unwrap()
        .is_false()); // "derivatives" has no space
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 1)
        .unwrap()
        .is_false()); // "equity trading" has space at position 6
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 2)
        .unwrap()
        .is_true()); // " leading" has space at position 0
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 3)
        .unwrap()
        .is_false()); // "trailing " has space at position 8
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 4)
        .unwrap()
        .is_false()); // "FX" has no space
}

#[test]
fn test_indexof_space_not_found() {
    let table = create_test_table();
    let mut evaluator = ArithmeticEvaluator::new(&table);

    // Test IndexOf(' ') = -1 - should only match strings without spaces
    let mut parser = Parser::new("SELECT * FROM test WHERE book.IndexOf(' ') = -1");
    let statement = parser.parse().expect("Failed to parse");
    let where_clause = statement.where_clause.expect("Expected WHERE clause");

    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 0)
        .unwrap()
        .is_true()); // "derivatives" has no space
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 1)
        .unwrap()
        .is_false()); // "equity trading" has space
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 2)
        .unwrap()
        .is_false()); // " leading" has space
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 3)
        .unwrap()
        .is_false()); // "trailing " has space
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 4)
        .unwrap()
        .is_true()); // "FX" has no space
}

#[test]
fn test_indexof_space_greater_than_zero() {
    let table = create_test_table();
    let mut evaluator = ArithmeticEvaluator::new(&table);

    // Test IndexOf(' ') > 0 - should match strings with space not at beginning
    let mut parser = Parser::new("SELECT * FROM test WHERE book.IndexOf(' ') > 0");
    let statement = parser.parse().expect("Failed to parse");
    let where_clause = statement.where_clause.expect("Expected WHERE clause");

    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 0)
        .unwrap()
        .is_false()); // "derivatives" has no space (-1 > 0 = false)
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 1)
        .unwrap()
        .is_true()); // "equity trading" has space at position 6 (6 > 0 = true)
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 2)
        .unwrap()
        .is_false()); // " leading" has space at position 0 (0 > 0 = false)
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 3)
        .unwrap()
        .is_true()); // "trailing " has space at position 8 (8 > 0 = true)
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 4)
        .unwrap()
        .is_false()); // "FX" has no space (-1 > 0 = false)
}

#[test]
fn test_indexof_greater_or_equal_zero() {
    let table = create_test_table();
    let mut evaluator = ArithmeticEvaluator::new(&table);

    // Test IndexOf(' ') >= 0 - should match all strings WITH spaces
    let mut parser = Parser::new("SELECT * FROM test WHERE book.IndexOf(' ') >= 0");
    let statement = parser.parse().expect("Failed to parse");
    let where_clause = statement.where_clause.expect("Expected WHERE clause");

    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 0)
        .unwrap()
        .is_false()); // "derivatives" has no space (-1 >= 0 = false)
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 1)
        .unwrap()
        .is_true()); // "equity trading" has space at position 6 (6 >= 0 = true)
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 2)
        .unwrap()
        .is_true()); // " leading" has space at position 0 (0 >= 0 = true)
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 3)
        .unwrap()
        .is_true()); // "trailing " has space at position 8 (8 >= 0 = true)
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 4)
        .unwrap()
        .is_false()); // "FX" has no space (-1 >= 0 = false)
}

#[test]
fn test_indexof_specific_positions() {
    let table = create_test_table();
    let mut evaluator = ArithmeticEvaluator::new(&table);

    // Test specific positions
    // "equity trading" has space at position 6
    let mut parser = Parser::new("SELECT * FROM test WHERE book.IndexOf(' ') = 6");
    let statement = parser.parse().expect("Failed to parse");
    let where_clause = statement.where_clause.expect("Expected WHERE clause");

    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 0)
        .unwrap()
        .is_false()); // "derivatives"
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 1)
        .unwrap()
        .is_true()); // "equity trading" - space at 6
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 2)
        .unwrap()
        .is_false()); // " leading" - space at 0
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 3)
        .unwrap()
        .is_false()); // "trailing " - space at 8
    assert!(evaluator
        .evaluate_predicate(&where_clause.expr, 4)
        .unwrap()
        .is_false()); // "FX"
}
