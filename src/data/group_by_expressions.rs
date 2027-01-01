// GROUP BY expression evaluation support

use anyhow::{anyhow, Result};
use fxhash::FxHashMap;
use std::sync::Arc;
use std::time::Duration;

use crate::data::arithmetic_evaluator::ArithmeticEvaluator;
use crate::data::data_view::DataView;
use crate::data::datatable::{DataColumn, DataRow, DataTable, DataValue};
use crate::data::query_engine::QueryEngine;
use crate::sql::aggregates::{contains_aggregate, is_aggregate_name};
use crate::sql::parser::ast::{ColumnRef, SelectItem, SqlExpression};
use crate::sql::parser::walk::{map_children, visit_all};
use tracing::debug;

/// Detailed phase information for GROUP BY operations
#[derive(Debug, Clone)]
pub struct GroupByPhaseInfo {
    pub total_rows: usize,
    pub num_groups: usize,
    pub num_expressions: usize,
    pub phase1_cardinality_estimation: Duration,
    pub phase2_key_building: Duration,
    pub phase2_expression_evaluation: Duration,
    pub phase3_dataview_creation: Duration,
    pub phase4_aggregation: Duration,
    pub phase4_having_evaluation: Duration,
    pub groups_filtered_by_having: usize,
    pub total_time: Duration,
}

/// Key for grouping rows - contains the evaluated expression values
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GroupKey(pub Vec<DataValue>);

/// Extension methods for QueryEngine to handle GROUP BY expressions
pub trait GroupByExpressions {
    /// Group rows by evaluating expressions for each row
    fn group_by_expressions(
        &self,
        view: DataView,
        group_by_exprs: &[SqlExpression],
    ) -> Result<FxHashMap<GroupKey, DataView>>;

    /// Apply GROUP BY with expressions to the view
    fn apply_group_by_expressions(
        &self,
        view: DataView,
        group_by_exprs: &[SqlExpression],
        select_items: &[SelectItem],
        having: Option<&SqlExpression>,
        case_insensitive: bool,
    ) -> Result<(DataView, GroupByPhaseInfo)>;
}

impl GroupByExpressions for QueryEngine {
    fn group_by_expressions(
        &self,
        view: DataView,
        group_by_exprs: &[SqlExpression],
    ) -> Result<FxHashMap<GroupKey, DataView>> {
        use std::time::Instant;
        let start = Instant::now();

        // Phase 1: Estimate cardinality for pre-sizing
        let phase1_start = Instant::now();
        let estimated_groups = self.estimate_group_cardinality(&view, group_by_exprs);
        let mut groups = FxHashMap::with_capacity_and_hasher(estimated_groups, Default::default());
        let mut group_rows: FxHashMap<GroupKey, Vec<usize>> =
            FxHashMap::with_capacity_and_hasher(estimated_groups, Default::default());
        let phase1_time = phase1_start.elapsed();
        debug!(
            "GROUP BY Phase 1 (cardinality estimation): {:?}, estimated {} groups",
            phase1_time, estimated_groups
        );

        // Phase 2: Process each visible row and build group keys
        let phase2_start = Instant::now();
        let visible_rows = view.get_visible_rows();
        let total_rows = visible_rows.len();
        debug!("GROUP BY Phase 2 starting: processing {} rows", total_rows);

        // OPTIMIZATION: Create evaluator once outside the loop!
        let mut evaluator = ArithmeticEvaluator::new(view.source())
            .with_case_insensitive(self.is_case_insensitive());

        // OPTIMIZATION: Pre-allocate key_values vector with the right capacity
        let mut key_values = Vec::with_capacity(group_by_exprs.len());

        for row_idx in visible_rows.iter().copied() {
            // Clear and reuse the vector instead of allocating new one
            key_values.clear();

            // Evaluate GROUP BY expressions for this row
            for expr in group_by_exprs {
                // An error is the query's error. Reading it as NULL put every
                // row of a misspelt key into one plausible group (P60).
                key_values.push(evaluator.evaluate(expr, row_idx)?);
            }

            let key = GroupKey(key_values.clone()); // Need to clone here for the key
            group_rows.entry(key).or_default().push(row_idx);
        }
        // With no keys the whole input is one group, even when it has no rows
        if group_by_exprs.is_empty() {
            group_rows.entry(GroupKey(Vec::new())).or_default();
        }
        let phase2_time = phase2_start.elapsed();
        debug!(
            "GROUP BY Phase 2 (expression evaluation & key building): {:?}, created {} unique keys",
            phase2_time,
            group_rows.len()
        );

        // Phase 3: Create DataViews for each group
        let phase3_start = Instant::now();
        for (key, rows) in group_rows {
            let mut group_view = DataView::new(view.source_arc());
            group_view = group_view.with_rows(rows);
            groups.insert(key, group_view);
        }
        let phase3_time = phase3_start.elapsed();
        debug!("GROUP BY Phase 3 (DataView creation): {:?}", phase3_time);

        let total_time = start.elapsed();
        debug!(
            "GROUP BY Total time: {:?} (P1: {:?}, P2: {:?}, P3: {:?})",
            total_time, phase1_time, phase2_time, phase3_time
        );

        Ok(groups)
    }

    fn apply_group_by_expressions(
        &self,
        view: DataView,
        group_by_exprs: &[SqlExpression],
        select_items: &[SelectItem],
        having: Option<&SqlExpression>,
        case_insensitive: bool,
    ) -> Result<(DataView, GroupByPhaseInfo)> {
        use std::time::Instant;
        let start = Instant::now();

        debug!(
            "apply_group_by_expressions - grouping by {} expressions, {} select items",
            group_by_exprs.len(),
            select_items.len()
        );

        // Phase 1: Build groups by evaluating expressions for each row
        let phase1_start = Instant::now();
        let groups = self.group_by_expressions(view.clone(), group_by_exprs)?;
        let phase1_time = phase1_start.elapsed();
        debug!(
            "apply_group_by_expressions Phase 1 (group building): {:?}, created {} groups",
            phase1_time,
            groups.len()
        );

        // HAVING reads its aggregates from columns computed for each group
        let mut having_aggregates = Vec::new();
        let having = having.map(|expr| take_aggregates(expr.clone(), &mut having_aggregates));

        check_columns_exist(
            &view,
            group_by_exprs,
            select_items,
            &having_aggregates,
            case_insensitive,
        )?;

        // The result has one column per SELECT item, in SELECT order. Keys that
        // are not selected are not output (P66); a clause that needs one gets it
        // from a hidden SELECT item (ORDER BY) or from the HAVING row below.
        let output = plan_output(group_by_exprs, select_items)?;
        let mut result_table = DataTable::new("grouped_result");
        for (name, _) in &output {
            result_table.add_column(DataColumn::new(name));
        }

        // HAVING sees every key under its own name, then the output columns, then
        // its own aggregates. One that is also selected is not computed again.
        let mut having_table = DataTable::new("having_eval");
        for (i, group_expr) in group_by_exprs.iter().enumerate() {
            having_table.add_column(DataColumn::new(&key_name(i, group_expr)));
        }
        for (name, _) in &output {
            having_table.add_column(DataColumn::new(name));
        }
        for i in 0..having_aggregates.len() {
            having_table.add_column(DataColumn::new(&having_aggregate_name(i)));
        }
        let selected_at: Vec<Option<usize>> = having_aggregates
            .iter()
            .map(|aggregate| {
                output.iter().position(|(_, value)| {
                    matches!(value, OutputValue::PerGroup(expr) if expressions_match(expr, aggregate))
                })
            })
            .collect();

        // Phase 2: Process each group (aggregate computation)
        let phase2_start = Instant::now();
        let mut aggregation_time = std::time::Duration::ZERO;
        let mut having_time = std::time::Duration::ZERO;
        let mut groups_processed = 0;
        let mut groups_filtered = 0;

        for (group_key, group_view) in groups {
            let agg_start = Instant::now();
            let group_rows = group_view.get_visible_rows();
            // A group has no rows only when there are no keys. Aggregates still have
            // a value then, and nothing else can be selected.
            let first_row = group_rows.first().copied().unwrap_or(0);
            let mut evaluator = ArithmeticEvaluator::new(group_view.source())
                .with_case_insensitive(case_insensitive)
                .with_visible_rows(group_rows);

            let mut row_values = Vec::with_capacity(output.len());
            for (_, value) in &output {
                row_values.push(match value {
                    OutputValue::Key(i) => group_key.0[*i].clone(),
                    // Unknown columns are already ruled out. What is left are
                    // data errors such as a zero divisor, which stay NULL for
                    // the group until P39 is settled.
                    OutputValue::PerGroup(expr) => evaluator
                        .evaluate(expr, first_row)
                        .unwrap_or(DataValue::Null),
                });
            }

            aggregation_time += agg_start.elapsed();

            // Evaluate HAVING clause if present
            let having_start = Instant::now();
            if let Some(having_expr) = &having {
                // Evaluate against a one-row table holding this group's values
                let mut temp_table = having_table.clone();
                let mut having_values = group_key.0.clone();
                having_values.extend(row_values.iter().cloned());
                for (aggregate, selected_at) in having_aggregates.iter().zip(&selected_at) {
                    having_values.push(match selected_at {
                        Some(i) => row_values[*i].clone(),
                        None => evaluator
                            .evaluate(aggregate, first_row)
                            .unwrap_or(DataValue::Null),
                    });
                }
                temp_table
                    .add_row(DataRow::new(having_values))
                    .map_err(|e| anyhow!("Failed to create temp table for HAVING: {}", e))?;

                // Evaluate HAVING expression
                let mut evaluator =
                    ArithmeticEvaluator::new(&temp_table).with_case_insensitive(case_insensitive);

                // Skip this group unless the condition is TRUE: FALSE and
                // UNKNOWN both drop it. The value is read with the one truth
                // rule, so text that is no boolean is an error (D4).
                if !evaluator.evaluate_predicate(having_expr, 0)?.is_true() {
                    groups_filtered += 1;
                    having_time += having_start.elapsed();
                    continue;
                }
            }
            having_time += having_start.elapsed();

            groups_processed += 1;

            // Add the row to the result table
            result_table
                .add_row(DataRow::new(row_values))
                .map_err(|e| anyhow!("Failed to add grouped row: {}", e))?;
        }

        let phase2_time = phase2_start.elapsed();
        let total_time = start.elapsed();

        debug!(
            "apply_group_by_expressions Phase 2 (aggregation): {:?}",
            phase2_time
        );
        debug!("  - Aggregation time: {:?}", aggregation_time);
        debug!("  - HAVING evaluation time: {:?}", having_time);
        debug!(
            "  - Groups processed: {}, filtered by HAVING: {}",
            groups_processed, groups_filtered
        );
        debug!(
            "apply_group_by_expressions Total time: {:?} (P1: {:?}, P2: {:?})",
            total_time, phase1_time, phase2_time
        );

        let phase_info = GroupByPhaseInfo {
            total_rows: view.row_count(),
            num_groups: groups_processed,
            num_expressions: group_by_exprs.len(),
            phase1_cardinality_estimation: Duration::ZERO, // Not tracked separately in phase1
            phase2_key_building: phase1_time,              // This is actually the grouping phase
            phase2_expression_evaluation: Duration::ZERO,  // Included in phase2_key_building
            phase3_dataview_creation: Duration::ZERO,      // Included in phase1_time
            phase4_aggregation: aggregation_time,
            phase4_having_evaluation: having_time,
            groups_filtered_by_having: groups_filtered,
            total_time,
        };

        Ok((DataView::new(Arc::new(result_table)), phase_info))
    }
}

/// Where one output column of a grouped query gets its value
enum OutputValue<'a> {
    /// The GROUP BY key at this position
    Key(usize),
    /// Evaluated once per group: an aggregate, or an expression over the keys,
    /// which has the same value on every row of the group
    PerGroup(&'a SqlExpression),
}

/// The column HAVING reads its aggregate number `i` from
fn having_aggregate_name(i: usize) -> String {
    format!("__having_agg_{}", i + 1)
}

/// Replace each aggregate in a HAVING expression with a reference to the column
/// holding its value, collecting the aggregates in column order. An aggregate is
/// taken whole, so its arguments are left alone, as is any subquery.
fn take_aggregates(expr: SqlExpression, found: &mut Vec<SqlExpression>) -> SqlExpression {
    if matches!(&expr, SqlExpression::FunctionCall { name, .. } if is_aggregate_name(name)) {
        let i = found
            .iter()
            .position(|known| expressions_match(known, &expr))
            .unwrap_or_else(|| {
                found.push(expr);
                found.len() - 1
            });
        return SqlExpression::Column(ColumnRef::unquoted(having_aggregate_name(i)));
    }
    map_children(expr, |child| take_aggregates(child, found))
}

/// The name a GROUP BY key goes by when no SELECT item names it
fn key_name(position: usize, group_expr: &SqlExpression) -> String {
    match group_expr {
        SqlExpression::Column(column_ref) => column_ref.name.clone(),
        _ => format!("group_expr_{}", position + 1),
    }
}

/// Map the SELECT list to named output columns, rejecting any item that is
/// neither grouped nor an aggregate.
fn plan_output<'a>(
    group_by_exprs: &[SqlExpression],
    select_items: &'a [SelectItem],
) -> Result<Vec<(String, OutputValue<'a>)>> {
    let mut output = Vec::new();

    for item in select_items {
        match item {
            SelectItem::Expression { expr, alias, .. } => {
                let key = group_by_exprs
                    .iter()
                    .position(|group_expr| expressions_match(expr, group_expr));
                let value = match key {
                    _ if contains_aggregate(expr) => OutputValue::PerGroup(expr),
                    Some(i) => OutputValue::Key(i),
                    None if depends_only_on_keys(expr, group_by_exprs) => {
                        OutputValue::PerGroup(expr)
                    }
                    None => {
                        return Err(anyhow!(
                            "Expression '{}' must appear in GROUP BY clause or be used in an aggregate function",
                            alias
                        ));
                    }
                };
                output.push((alias.clone(), value));
            }
            SelectItem::Column { column, .. } => {
                let key = group_by_exprs.iter().position(
                    |expr| matches!(expr, SqlExpression::Column(name) if name.name == column.name),
                );
                let Some(i) = key else {
                    return Err(anyhow!(
                        "Column '{}' must appear in GROUP BY clause or be used in an aggregate function",
                        column.name
                    ));
                };
                output.push((column.name.clone(), OutputValue::Key(i)));
            }
            SelectItem::Star { .. } | SelectItem::StarExclude { .. }
                if group_by_exprs.is_empty() =>
            {
                return Err(anyhow!("SELECT * needs a GROUP BY to be used with HAVING"));
            }
            // In a grouped query `*` means the grouping keys
            SelectItem::Star { .. } => {
                for (i, group_expr) in group_by_exprs.iter().enumerate() {
                    output.push((key_name(i, group_expr), OutputValue::Key(i)));
                }
            }
            SelectItem::StarExclude {
                excluded_columns, ..
            } => {
                for (i, group_expr) in group_by_exprs.iter().enumerate() {
                    let name = key_name(i, group_expr);
                    if !excluded_columns
                        .iter()
                        .any(|excluded| excluded.eq_ignore_ascii_case(&name))
                    {
                        output.push((name, OutputValue::Key(i)));
                    }
                }
            }
        }
    }

    Ok(output)
}

/// Whether every column `expr` reads is grouped, as in
/// `SELECT user_id + 10 ... GROUP BY user_id`, which standard SQL allows.
fn depends_only_on_keys(expr: &SqlExpression, group_by_exprs: &[SqlExpression]) -> bool {
    let mut referenced = Vec::new();
    collect_column_refs(expr, &mut referenced);
    !referenced.is_empty()
        && referenced.iter().all(|column| {
            group_by_exprs
                .iter()
                .any(|group_expr| expression_references_column(group_expr, column))
        })
}

/// Fail if a GROUP BY key, SELECT expression or HAVING aggregate names a column
/// that does not exist, using the evaluator's own resolution.
///
/// Checked up front because evaluation cannot be relied on to notice: it never
/// happens when no rows match, and a grouped aggregate reads an error as NULL.
fn check_columns_exist(
    view: &DataView,
    group_by_exprs: &[SqlExpression],
    select_items: &[SelectItem],
    having_aggregates: &[SqlExpression],
    case_insensitive: bool,
) -> Result<()> {
    let table = view.source();
    if table.row_count() == 0 {
        return Ok(());
    }

    let mut columns = Vec::new();
    let selected = select_items.iter().filter_map(|item| match item {
        SelectItem::Expression { expr, .. } => Some(expr),
        _ => None,
    });
    for expr in group_by_exprs
        .iter()
        .chain(selected)
        .chain(having_aggregates)
    {
        visit_all(expr, &mut |e| {
            if let SqlExpression::Column(column) = e {
                if column.name != "*" {
                    columns.push(e);
                }
            }
        });
    }

    let mut evaluator = ArithmeticEvaluator::new(table).with_case_insensitive(case_insensitive);
    for column in columns {
        evaluator.evaluate(column, 0)?;
    }
    Ok(())
}

/// Check if two expressions are equivalent (for GROUP BY validation)
fn expressions_match(expr1: &SqlExpression, expr2: &SqlExpression) -> bool {
    // Simple equality check for now
    // Could be enhanced to handle semantic equivalence
    format!("{:?}", expr1) == format!("{:?}", expr2)
}

/// Recursively collect every column name referenced inside an expression.
/// Used to validate that computed SELECT items in a GROUP BY query depend
/// only on grouped columns.
fn collect_column_refs(expr: &SqlExpression, out: &mut Vec<String>) {
    match expr {
        SqlExpression::Column(col_ref) => out.push(col_ref.name.clone()),
        SqlExpression::BinaryOp { left, right, .. } => {
            collect_column_refs(left, out);
            collect_column_refs(right, out);
        }
        SqlExpression::FunctionCall { args, .. } => {
            for arg in args {
                collect_column_refs(arg, out);
            }
        }
        SqlExpression::Between { expr, lower, upper } => {
            collect_column_refs(expr, out);
            collect_column_refs(lower, out);
            collect_column_refs(upper, out);
        }
        SqlExpression::Not { expr } => collect_column_refs(expr, out),
        SqlExpression::CaseExpression {
            when_branches,
            else_branch,
        } => {
            for branch in when_branches {
                collect_column_refs(&branch.condition, out);
                collect_column_refs(&branch.result, out);
            }
            if let Some(else_expr) = else_branch {
                collect_column_refs(else_expr, out);
            }
        }
        SqlExpression::SimpleCaseExpression {
            expr,
            when_branches,
            else_branch,
        } => {
            collect_column_refs(expr, out);
            for branch in when_branches {
                collect_column_refs(&branch.value, out);
                collect_column_refs(&branch.result, out);
            }
            if let Some(else_expr) = else_branch {
                collect_column_refs(else_expr, out);
            }
        }
        // Literals, NULL, subqueries, etc. — no plain column refs to collect
        _ => {}
    }
}

/// Check if an expression references a column
fn expression_references_column(expr: &SqlExpression, column: &str) -> bool {
    match expr {
        SqlExpression::Column(name) => name == column,
        SqlExpression::BinaryOp { left, right, .. } => {
            expression_references_column(left, column)
                || expression_references_column(right, column)
        }
        SqlExpression::FunctionCall { args, .. } => args
            .iter()
            .any(|arg| expression_references_column(arg, column)),
        SqlExpression::Between { expr, lower, upper } => {
            expression_references_column(expr, column)
                || expression_references_column(lower, column)
                || expression_references_column(upper, column)
        }
        _ => false,
    }
}
