use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::ClickhouseDialect;

/// Parse ClickHouse `WITH TOTALS` modifier on GROUP BY clause
#[inline]
pub fn parse_clickhouse_with_totals_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordWith));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // WITH
  context.eat_next_significant_token::<ClickhouseDialect>(); // TOTALS
  context.builder.finish_node(WithTotalsClause);
}

/// Parse ClickHouse `PREWHERE expr` clause (early filter before WHERE)
#[inline]
pub fn parse_clickhouse_prewhere_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordPrewhere));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>();
  ClickhouseDialect::parse_expression(context);
  context.builder.finish_node(PrewhereClause);
}

/// Parse ClickHouse `ARRAY JOIN expr [AS alias] [, expr [AS alias]] ...`
#[inline]
pub fn parse_clickhouse_array_join_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordArray));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // ARRAY
  context.eat_next_significant_token::<ClickhouseDialect>(); // JOIN
  // Array expressions (comma-separated, each can be `expr AS alias`)
  ClickhouseDialect::parse_table_expression(context);
  while context.eat_if::<ClickhouseDialect>(Comma) {
    ClickhouseDialect::parse_table_expression(context);
  }
  context.builder.finish_node(ArrayJoinClause);
}

/// Parse ClickHouse `FORMAT FormatName` output format clause at end of SELECT
#[inline]
pub fn parse_clickhouse_format_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordFormat));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // FORMAT
  context.eat_next_significant_token::<ClickhouseDialect>(); // format name (e.g. TabSeparated)
  context.builder.finish_node(FormatClause);
}

/// Parse ClickHouse `GLOBAL IN (...)` / `GLOBAL NOT IN (...)` broadcast subquery predicate
/// GLOBAL causes the subquery to be evaluated on the initiator and broadcast to all shards
#[inline]
pub fn parse_clickhouse_global_in_expression(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordGlobal));
  context.eat_next_significant_token::<ClickhouseDialect>(); // GLOBAL
  context.parse_in_expression::<ClickhouseDialect>(config);
}

/// Parse ClickHouse `SETTINGS key = val [, key = val ...]` clause
#[inline]
pub fn parse_clickhouse_settings_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordSettings));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>();
  ClickhouseDialect::parse_expression(context);
  while context.eat_if::<ClickhouseDialect>(Comma) {
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(SettingsClause);
}

/// Parse ClickHouse `WITH ROLLUP` modifier on GROUP BY clause
#[inline]
pub fn parse_clickhouse_with_rollup_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordWith));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // WITH
  context.eat_next_significant_token::<ClickhouseDialect>(); // ROLLUP
  context.builder.finish_node(WithRollupClause);
}

/// Parse ClickHouse `WITH CUBE` modifier on GROUP BY clause
#[inline]
pub fn parse_clickhouse_with_cube_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordWith));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // WITH
  context.eat_next_significant_token::<ClickhouseDialect>(); // CUBE
  context.builder.finish_node(WithCubeClause);
}

/// Parse ClickHouse `LIMIT n BY expr [, expr]`: limit per group clause
#[inline]
pub fn parse_clickhouse_limit_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordBy));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // BY
  ClickhouseDialect::parse_expression(context);
  while context.eat_if::<ClickhouseDialect>(Comma) {
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(LimitByClause);
}

/// Parse ClickHouse `WITH FILL [FROM n] [TO m] [STEP s] [INTERPOLATE (col AS expr)]` ORDER BY modifier
#[inline]
pub fn parse_clickhouse_with_fill_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordWith));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // WITH
  context.eat_next_significant_token::<ClickhouseDialect>(); // FILL
  if context.eat_if::<ClickhouseDialect>(KeywordFrom) {
    ClickhouseDialect::parse_expression(context);
  }
  if context.eat_if::<ClickhouseDialect>(KeywordTo) {
    ClickhouseDialect::parse_expression(context);
  }
  if context.eat_if::<ClickhouseDialect>(KeywordStep) {
    ClickhouseDialect::parse_expression(context);
  }
  if context.eat_if::<ClickhouseDialect>(KeywordInterpolate) {
    // INTERPOLATE (col AS expr [, col AS expr])
    if context.eat_if::<ClickhouseDialect>(LParen) {
      while !context.is_at_end() && !context.is_at_significant_kind::<ClickhouseDialect>(RParen) {
        ClickhouseDialect::parse_expression(context);
        if !context.eat_if::<ClickhouseDialect>(Comma) {
          break;
        }
      }
      context.eat_if::<ClickhouseDialect>(RParen);
    }
  }
  context.builder.finish_node(WithFillClause);
}

/// Parse ClickHouse `INTO OUTFILE 'path'` output file clause at end of SELECT
#[inline]
pub fn parse_clickhouse_outfile_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordInto));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // INTO
  context.eat_next_significant_token::<ClickhouseDialect>(); // OUTFILE
  context.eat_next_significant_token::<ClickhouseDialect>(); // 'path'
  context.builder.finish_node(OutfileClause);
}

/// Parse ClickHouse `WITH TIES` post-modifier for LIMIT clause
#[inline]
pub fn parse_clickhouse_limit_with_ties(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordWith));
  context.eat_next_significant_token::<ClickhouseDialect>(); // WITH
  context.eat_next_significant_token::<ClickhouseDialect>(); // TIES
}

/// Parse ClickHouse `[expr, ...]` array literal (shorthand without ARRAY keyword)
/// This is an expression prefix atom handler registered for `[`
#[inline]
pub fn parse_clickhouse_array_literal(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig<'_>,
) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(LBracket));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // [
  if !context.is_at_significant_kind::<ClickhouseDialect>(RBracket) {
    ClickhouseDialect::parse_expression(context);
    while context.eat_if::<ClickhouseDialect>(Comma) {
      if context.is_at_significant_kind::<ClickhouseDialect>(RBracket) {
        break;
      }
      ClickhouseDialect::parse_expression(context);
    }
  }
  context.expect::<ClickhouseDialect>(
    RBracket,
    OreqlDiagnosticKind::ExpectedToken { expected: "]" },
  );
  context.builder.finish_node(ArrayExpression);
}
