// Navigation and distribution window functions: LAG, LEAD, NTH_VALUE, NTILE,
// PERCENT_RANK and CUME_DIST.

use anyhow::{anyhow, Result};

use super::{ExpressionEvaluator, WindowFunction};
use crate::data::datatable::DataValue;
use crate::sql::parser::ast::SqlExpression;
use crate::sql::window_context::WindowContext;

/// Evaluate an integer argument. `None` means the argument was NULL.
fn integer_arg(
    function: &str,
    what: &str,
    arg: &SqlExpression,
    row_index: usize,
    evaluator: &mut dyn ExpressionEvaluator,
) -> Result<Option<i64>> {
    match evaluator.evaluate(arg, row_index)? {
        DataValue::Integer(i) => Ok(Some(i)),
        DataValue::Null => Ok(None),
        _ => Err(anyhow!("{function} {what} must be an integer")),
    }
}

/// The shared body of `LAG(expr [, offset [, default]])` and `LEAD(...)`.
///
/// The default applies only when the target row is outside the partition. A
/// target row that exists and holds NULL yields that NULL.
fn value_at_offset(
    function: &str,
    direction: i64,
    context: &WindowContext,
    row_index: usize,
    args: &[SqlExpression],
    evaluator: &mut dyn ExpressionEvaluator,
) -> Result<DataValue> {
    let offset = match args.get(1) {
        Some(arg) => match integer_arg(function, "offset", arg, row_index, evaluator)? {
            Some(offset) => offset,
            None => return Ok(DataValue::Null),
        },
        None => 1,
    };

    match context.get_row_at_offset(row_index, offset.saturating_mul(direction)) {
        Some(target_row) => evaluator.evaluate(&args[0], target_row),
        None => match args.get(2) {
            Some(default) => evaluator.evaluate(default, row_index),
            None => Ok(DataValue::Null),
        },
    }
}

fn validate_offset_args(function: &str, args: &[SqlExpression]) -> Result<()> {
    if args.is_empty() || args.len() > 3 {
        return Err(anyhow!("{function} requires 1 to 3 arguments"));
    }
    Ok(())
}

fn validate_no_args(function: &str, args: &[SqlExpression]) -> Result<()> {
    if !args.is_empty() {
        return Err(anyhow!("{function} takes no arguments"));
    }
    Ok(())
}

/// LAG(expr, offset, default)
pub struct LagFunction;

impl WindowFunction for LagFunction {
    fn name(&self) -> &str {
        "LAG"
    }

    fn description(&self) -> &str {
        "Access data from a previous row in the same result set"
    }

    fn signature(&self) -> &str {
        "LAG(expr, offset, default) OVER (...)"
    }

    fn compute(
        &self,
        context: &WindowContext,
        row_index: usize,
        args: &[SqlExpression],
        evaluator: &mut dyn ExpressionEvaluator,
    ) -> Result<DataValue> {
        value_at_offset("LAG", -1, context, row_index, args, evaluator)
    }

    fn validate_args(&self, args: &[SqlExpression]) -> Result<()> {
        validate_offset_args("LAG", args)
    }
}

/// LEAD(expr, offset, default)
pub struct LeadFunction;

impl WindowFunction for LeadFunction {
    fn name(&self) -> &str {
        "LEAD"
    }

    fn description(&self) -> &str {
        "Access data from a following row in the same result set"
    }

    fn signature(&self) -> &str {
        "LEAD(expr, offset, default) OVER (...)"
    }

    fn compute(
        &self,
        context: &WindowContext,
        row_index: usize,
        args: &[SqlExpression],
        evaluator: &mut dyn ExpressionEvaluator,
    ) -> Result<DataValue> {
        value_at_offset("LEAD", 1, context, row_index, args, evaluator)
    }

    fn validate_args(&self, args: &[SqlExpression]) -> Result<()> {
        validate_offset_args("LEAD", args)
    }
}

/// NTH_VALUE(expr, n): the value at the nth row (1-based) of the frame, or
/// NULL when the frame has no such row.
pub struct NthValueFunction;

impl WindowFunction for NthValueFunction {
    fn name(&self) -> &str {
        "NTH_VALUE"
    }

    fn description(&self) -> &str {
        "Returns the value at the nth row of the window frame"
    }

    fn signature(&self) -> &str {
        "NTH_VALUE(expr, n) OVER (...)"
    }

    fn compute(
        &self,
        context: &WindowContext,
        row_index: usize,
        args: &[SqlExpression],
        evaluator: &mut dyn ExpressionEvaluator,
    ) -> Result<DataValue> {
        let nth = integer_arg("NTH_VALUE", "position", &args[1], row_index, evaluator)?
            .and_then(|n| usize::try_from(n).ok())
            .and_then(|n| n.checked_sub(1));

        match nth.and_then(|index| context.get_frame_rows(row_index).get(index).copied()) {
            Some(target_row) => evaluator.evaluate(&args[0], target_row),
            None => Ok(DataValue::Null),
        }
    }

    fn validate_args(&self, args: &[SqlExpression]) -> Result<()> {
        if args.len() != 2 {
            return Err(anyhow!("NTH_VALUE requires exactly 2 arguments"));
        }
        Ok(())
    }
}

/// NTILE(n): split the partition into n buckets as evenly as possible, the
/// earlier buckets taking the remainder.
pub struct NtileFunction;

impl WindowFunction for NtileFunction {
    fn name(&self) -> &str {
        "NTILE"
    }

    fn description(&self) -> &str {
        "Distributes rows into a specified number of groups"
    }

    fn signature(&self) -> &str {
        "NTILE(n) OVER (...)"
    }

    fn compute(
        &self,
        context: &WindowContext,
        row_index: usize,
        args: &[SqlExpression],
        evaluator: &mut dyn ExpressionEvaluator,
    ) -> Result<DataValue> {
        let Some(buckets) = integer_arg("NTILE", "bucket count", &args[0], row_index, evaluator)?
        else {
            return Ok(DataValue::Null);
        };
        if buckets <= 0 {
            return Err(anyhow!("NTILE bucket count must be greater than zero"));
        }
        let Some(row) = context.get_peer_position(row_index) else {
            return Ok(DataValue::Null);
        };

        let position = row.position as i64;
        let rows = row.partition_rows as i64;
        let small = rows / buckets;
        let large_buckets = rows % buckets;
        let rows_in_large = large_buckets * (small + 1);

        // `small` is only 0 when every row falls in the large buckets.
        let bucket = if position < rows_in_large {
            position / (small + 1)
        } else {
            large_buckets + (position - rows_in_large) / small
        };
        Ok(DataValue::Integer(bucket + 1))
    }

    fn validate_args(&self, args: &[SqlExpression]) -> Result<()> {
        if args.len() != 1 {
            return Err(anyhow!("NTILE requires exactly 1 argument"));
        }
        Ok(())
    }
}

/// PERCENT_RANK(): (rank - 1) / (partition rows - 1), or 0 for a lone row.
pub struct PercentRankFunction;

impl WindowFunction for PercentRankFunction {
    fn name(&self) -> &str {
        "PERCENT_RANK"
    }

    fn description(&self) -> &str {
        "Calculates the relative rank of a row as a fraction from 0 to 1"
    }

    fn signature(&self) -> &str {
        "PERCENT_RANK() OVER (...)"
    }

    fn compute(
        &self,
        context: &WindowContext,
        row_index: usize,
        _args: &[SqlExpression],
        _evaluator: &mut dyn ExpressionEvaluator,
    ) -> Result<DataValue> {
        Ok(match context.get_peer_position(row_index) {
            Some(row) if row.partition_rows > 1 => {
                DataValue::Float(row.first_peer as f64 / (row.partition_rows - 1) as f64)
            }
            Some(_) => DataValue::Float(0.0),
            None => DataValue::Null,
        })
    }

    fn validate_args(&self, args: &[SqlExpression]) -> Result<()> {
        validate_no_args("PERCENT_RANK", args)
    }
}

/// CUME_DIST(): the fraction of the partition at or before this row's peers.
pub struct CumeDistFunction;

impl WindowFunction for CumeDistFunction {
    fn name(&self) -> &str {
        "CUME_DIST"
    }

    fn description(&self) -> &str {
        "Calculates the cumulative distribution of a value"
    }

    fn signature(&self) -> &str {
        "CUME_DIST() OVER (...)"
    }

    fn compute(
        &self,
        context: &WindowContext,
        row_index: usize,
        _args: &[SqlExpression],
        _evaluator: &mut dyn ExpressionEvaluator,
    ) -> Result<DataValue> {
        Ok(match context.get_peer_position(row_index) {
            Some(row) => DataValue::Float((row.last_peer + 1) as f64 / row.partition_rows as f64),
            None => DataValue::Null,
        })
    }

    fn validate_args(&self, args: &[SqlExpression]) -> Result<()> {
        validate_no_args("CUME_DIST", args)
    }
}
