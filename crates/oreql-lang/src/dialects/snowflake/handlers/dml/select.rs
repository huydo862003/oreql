use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ExpressionConfig, ParserContext};
use crate::dialects::SnowflakeDialect;

/// Parse Snowflake `SAMPLE [method] (expr [PERCENT|ROWS])` table postfix
///
/// Snowflake supports `SAMPLE` as an alias for `TABLESAMPLE`:
///   `FROM t SAMPLE (10)`              samples 10 percent (default)
///   `FROM t SAMPLE BERNOULLI (10)`    Bernoulli method, 10 percent
///   `FROM t SAMPLE SYSTEM (10)`       system/block method
///   `FROM t SAMPLE ROW (10)`          row-based, alias for BERNOULLI
///   `FROM t SAMPLE (10 ROWS)`         10 rows
#[inline]
pub fn parse_snowflake_sample_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordSample));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // SAMPLE
  // Optional sampling method before `(` (e.g. BERNOULLI, SYSTEM, ROW, BLOCK)
  if !context.is_at_significant_kind::<SnowflakeDialect>(LParen) {
    SnowflakeDialect::parse_identifier(context);
  }
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  SnowflakeDialect::parse_expression(context);
  // Optional unit keyword: PERCENT or ROWS / ROW
  if matches!(
    context.next_significant_kind::<SnowflakeDialect>(),
    KeywordPercent | KeywordRows | KeywordRow
  ) {
    context.eat_next_significant_token::<SnowflakeDialect>();
  }
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(TableSampleClause);
  context.builder.finish_node(TableSampleExpression);
}

/// Parse Snowflake `AT (TIMESTAMP => expr | OFFSET => expr | STATEMENT => id)` table postfix (time travel)
#[inline]
pub fn parse_snowflake_at_time_travel(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordAt));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // AT
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  // key => value pair (e.g. TIMESTAMP => expr, OFFSET => expr, STATEMENT => id)
  SnowflakeDialect::parse_identifier(context);
  context.expect::<SnowflakeDialect>(
    FatArrow,
    OreqlDiagnosticKind::ExpectedToken { expected: "=>" },
  );
  SnowflakeDialect::parse_expression(context);
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(TimeTravelClause);
  context.builder.finish_node(TimeTravelExpression);
}

/// Parse Snowflake `BEFORE (STATEMENT => id)` table postfix (time travel)
#[inline]
pub fn parse_snowflake_before_time_travel(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordBefore));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // BEFORE
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  SnowflakeDialect::parse_identifier(context);
  context.expect::<SnowflakeDialect>(
    FatArrow,
    OreqlDiagnosticKind::ExpectedToken { expected: "=>" },
  );
  SnowflakeDialect::parse_expression(context);
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(TimeTravelClause);
  context.builder.finish_node(TimeTravelExpression);
}

/// Parse Snowflake `CHANGES (INFORMATION => DEFAULT|APPEND_ONLY) AT (...)` table postfix (change tracking)
#[inline]
pub fn parse_snowflake_changes_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordChanges));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // CHANGES
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  // key => value pair (INFORMATION => DEFAULT|APPEND_ONLY)
  SnowflakeDialect::parse_identifier(context);
  context.expect::<SnowflakeDialect>(
    FatArrow,
    OreqlDiagnosticKind::ExpectedToken { expected: "=>" },
  );
  SnowflakeDialect::parse_expression(context);
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(TimeTravelClause);
  context.builder.finish_node(TimeTravelExpression);
}

/// Parse Snowflake `END (TIMESTAMP => expr | OFFSET => expr | STATEMENT => id)` table postfix (change tracking range end)
#[inline]
pub fn parse_snowflake_end_time_travel(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordEnd));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // END
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  SnowflakeDialect::parse_identifier(context);
  context.expect::<SnowflakeDialect>(
    FatArrow,
    OreqlDiagnosticKind::ExpectedToken { expected: "=>" },
  );
  SnowflakeDialect::parse_expression(context);
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(TimeTravelClause);
  context.builder.finish_node(TimeTravelExpression);
}

/// Parse `expr.$n`: qualified positional reference in Snowflake (e.g. t.$1)
#[inline]
pub fn parse_snowflake_dot_expression(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig<'_>,
) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(Dot));
  context.eat_next_significant_token::<SnowflakeDialect>(); // .
  if context.is_at_significant_kind::<SnowflakeDialect>(Star) {
    context.eat_next_significant_token::<SnowflakeDialect>();
    context.builder.finish_node(QualifiedStarExpression);
  } else if context.is_at_significant_kind::<SnowflakeDialect>(SessionParameter) {
    // t.$1 qualified positional reference
    context.eat_next_significant_token::<SnowflakeDialect>(); // $n
    context.builder.finish_node(DotExpression);
  } else {
    SnowflakeDialect::parse_identifier(context);
    context.builder.finish_node(DotExpression);
  }
}

/// Parse `expr:field` Snowflake semi-structured colon access (infix handler)
#[inline]
pub fn parse_snowflake_colon_access(
  context: &mut ParserContext<'_>,
  _config: &ExpressionConfig<'_>,
) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(Colon));
  context.eat_next_significant_token::<SnowflakeDialect>(); // :
  SnowflakeDialect::parse_identifier(context);
  context.builder.finish_node(DotExpression);
}

/// Parse `expr ->> path` JSON access-text expression (infix handler)
#[inline]
pub fn parse_snowflake_json_access_text(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(DArrow));
  context.eat_next_significant_token::<SnowflakeDialect>(); // ->>
  context.parse_expression_binding_power::<SnowflakeDialect>(config, 10);
  context.builder.finish_node(JsonAccessTextExpression);
}

/// Parse `{...}` Snowflake object constructor (prefix expression handler)
///
/// Handles:
///   `{*}`                  : all columns as object
///   `{* ILIKE 'pattern'}`  : columns matching pattern
///   `{* EXCLUDE (a, b)}`   : all columns except listed
///   `{'key': value, ...}`  : explicit key/value pairs
#[inline]
pub fn parse_snowflake_object_construct(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(LBrace));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // {
  if !context.is_at_significant_kind::<SnowflakeDialect>(RBrace) {
    if context.is_at_significant_kind::<SnowflakeDialect>(Star) {
      // {*}, {* ILIKE 'pat'}, {* EXCLUDE (...)}
      let star_checkpoint = context.builder.checkpoint();
      SnowflakeDialect::parse_expression(context);
      // Handle `* EXCLUDE (cols)` - EXCLUDE is not an infix operator
      if matches!(
        context.next_significant_kind::<SnowflakeDialect>(),
        KeywordExcept | KeywordExclude
      ) {
        context.builder.start_node_at(star_checkpoint);
        context.parse_select_except_modifier::<SnowflakeDialect>();
      }
    } else {
      // {'key': value, ...}: explicit key-value pairs
      parse_snowflake_object_kv(context, config);
      while context.eat_if::<SnowflakeDialect>(Comma) {
        parse_snowflake_object_kv(context, config);
      }
    }
  }
  context.expect::<SnowflakeDialect>(
    RBrace,
    OreqlDiagnosticKind::ExpectedToken { expected: "}" },
  );
  context.builder.finish_node(ObjectConstructExpression);
}

/// Parse `MATCH_CONDITION (cond)` clause inside ASOF JOIN (Snowflake)
pub fn parse_snowflake_match_condition_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordMatchCondition));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // MATCH_CONDITION
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  SnowflakeDialect::parse_expression(context);
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(MatchConditionClause);
}

/// [Dispatch handler] Parse Snowflake `@stage` or `@~/path` stage reference in FROM clause
pub fn parse_snowflake_stage_reference(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(At));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // @
  // consume path: identifier, tilde, slash, dot segments
  while matches!(
    context.next_significant_kind::<SnowflakeDialect>(),
    Identifier | KeywordStage | Tilde | Dot | Slash
  ) {
    context.eat_next_significant_token::<SnowflakeDialect>();
  }
  context.builder.finish_node(StageExpression);
}

/// Parse Snowflake `START WITH condition` hierarchical query clause
#[inline]
pub fn parse_snowflake_start_with_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // START WITH
  SnowflakeDialect::parse_expression(context);
  context.builder.finish_node(StartWithClause);
}

/// Parse Snowflake `CONNECT BY [NOCYCLE] condition` hierarchical query clause
#[inline]
pub fn parse_snowflake_connect_by_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // CONNECT BY
  context.eat_if::<SnowflakeDialect>(KeywordNocycle);
  SnowflakeDialect::parse_expression(context);
  context.builder.finish_node(ConnectByClause);
}

/// Parse `PRIOR expr` prefix unary operator (hierarchical query)
///
/// PRIOR has very low precedence: it consumes the entire right-hand expression
/// including comparison operators: `PRIOR emp_id = mgr_id` -> `PRIOR (emp_id = mgr_id)`
#[inline]
pub fn parse_snowflake_prior_prefix(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  context.builder.start_node();
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // PRIOR
  context.builder.finish_node(Operator);
  context.parse_expression_binding_power::<SnowflakeDialect>(config, 0);
  context.builder.finish_node(UnaryExpression);
}

/// Parse `CONNECT_BY_ROOT expr` prefix unary operator (hierarchical query)
#[inline]
pub fn parse_snowflake_connect_by_root_prefix(
  context: &mut ParserContext<'_>,
  config: &ExpressionConfig<'_>,
) {
  context.builder.start_node();
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // CONNECT_BY_ROOT
  context.builder.finish_node(Operator);
  context.parse_expression_binding_power::<SnowflakeDialect>(config, 90);
  context.builder.finish_node(UnaryExpression);
}

/// Parse a single `'key': value` pair inside `{...}`
fn parse_snowflake_object_kv(context: &mut ParserContext<'_>, config: &ExpressionConfig<'_>) {
  // Parse key (stop before colon infix with BP=200 by using min_bp=201)
  context.parse_expression_binding_power::<SnowflakeDialect>(config, 201);
  context.expect::<SnowflakeDialect>(
    Colon,
    OreqlDiagnosticKind::ExpectedToken { expected: ":" },
  );
  SnowflakeDialect::parse_expression(context);
}
