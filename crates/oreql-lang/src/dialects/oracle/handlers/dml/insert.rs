use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, InsertConfig, ParserContext};
use crate::dialects::OracleDialect;

/* Backbone hook implementations */

/// [Backbone hook + Dispatch handler] Parse Oracle `INSERT {ALL | FIRST} ... SELECT ...`
/// or delegate to standard `INSERT`
/// (called from `OracleDialect::parse_insert`; also wired via statement dispatch)
#[inline]
pub fn parse_oracle_insert(context: &mut ParserContext<'_>) {
  let second_idx = context.get_token_index_of_nth_significant::<OracleDialect>(1);
  let second_kind = context.peek_nth_token::<OracleDialect>(second_idx).kind;
  if !matches!(
    second_kind,
    OreqlSyntaxKind::KeywordAll | OreqlSyntaxKind::KeywordFirst
  ) {
    context.parse_insert::<OracleDialect>(&InsertConfig::from_dialect::<
      OracleDialect,
    >());
    return;
  }
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // INSERT
  context.eat_next_significant_token::<OracleDialect>(); // ALL | FIRST
  while matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordWhen | OreqlSyntaxKind::KeywordElse | OreqlSyntaxKind::KeywordInto
  ) {
    if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordWhen) {
      OracleDialect::parse_expression(context);
      context.expect::<OracleDialect>(
        OreqlSyntaxKind::KeywordThen,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: "THEN" },
      );
    } else if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordElse) {
      // ELSE INTO ...
    }
    while context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordInto) {
      context.builder.start_node();
      context.eat_next_significant_token::<OracleDialect>(); // INTO
      context.parse_table_target::<OracleDialect>();
      if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
        context.parse_parenthesized_column_reference_list::<OracleDialect>();
      }
      context.builder.finish_node(OreqlSyntaxKind::IntoClause);
      if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordValues) {
        context.builder.start_node();
        context.eat_next_significant_token::<OracleDialect>(); // VALUES
        OracleDialect::parse_expression(context);
        context.builder.finish_node(OreqlSyntaxKind::ValuesClause);
      }
    }
  }
  OracleDialect::parse_dml_query_statement(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::InsertStatement);
}

/* Dispatch handlers */

/// [Dispatch handler] Parse Oracle `INSERT ... LOG ERRORS [INTO table] [(expr)] [REJECT LIMIT {n|UNLIMITED}]`
/// (wired via `insert_post_body_clauses`)
#[inline]
pub fn parse_oracle_insert_log_errors(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // LOG
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Identifier) {
    context.eat_next_significant_token::<OracleDialect>(); // ERRORS
  }
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordInto) {
    OracleDialect::parse_name_reference(context);
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    OracleDialect::parse_expression(context);
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Identifier) {
    context.eat_next_significant_token::<OracleDialect>(); // REJECT
    if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordLimit) {
      OracleDialect::parse_expression(context);
    }
  }
}

/// [Dispatch handler] Parse Oracle `RETURNING ... INTO target` (wired via `insert_post_body_clauses`)
#[inline]
pub fn parse_oracle_returning_into(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // INTO
  OracleDialect::parse_name_reference(context);
  context.builder.finish_node(OreqlSyntaxKind::IntoClause);
}
