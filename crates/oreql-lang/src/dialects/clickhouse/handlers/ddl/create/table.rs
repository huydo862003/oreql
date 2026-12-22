use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::ClickhouseDialect;

/// [Dispatch handler] Parse ClickHouse `CODEC(...)` column compression codec constraint
#[inline]
pub fn parse_clickhouse_codec_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordCodec));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // CODEC
  // Eat the parenthesized codec list as a raw paren group
  if context.eat_if::<ClickhouseDialect>(LParen) {
    while !context.is_at_end() && !context.is_at_significant_kind::<ClickhouseDialect>(RParen) {
      ClickhouseDialect::parse_expression(context);
      if !context.eat_if::<ClickhouseDialect>(Comma) {
        break;
      }
    }
    context.eat_if::<ClickhouseDialect>(RParen);
  }
  context.builder.finish_node(CodecConstraint);
}

/// [Dispatch handler] Parse ClickHouse `STATISTICS(type)` column statistics constraint
#[inline]
pub fn parse_clickhouse_statistics_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordStatistics));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // STATISTICS
  if context.eat_if::<ClickhouseDialect>(LParen) {
    while !context.is_at_end() && !context.is_at_significant_kind::<ClickhouseDialect>(RParen) {
      ClickhouseDialect::parse_expression(context);
      if !context.eat_if::<ClickhouseDialect>(Comma) {
        break;
      }
    }
    context.eat_if::<ClickhouseDialect>(RParen);
  }
  context.builder.finish_node(CodecConstraint);
}

/// [Dispatch handler] Parse ClickHouse `MATERIALIZED expr` / `ALIAS expr` / `EPHEMERAL [val]` column constraint
#[inline]
pub fn parse_clickhouse_column_expression_constraint(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // MATERIALIZED | ALIAS | EPHEMERAL
  // For EPHEMERAL, expression is optional (can be just EPHEMERAL)
  if !context.is_at_statement_end::<ClickhouseDialect>()
    && !context.is_at_significant_kind::<ClickhouseDialect>(Comma)
  {
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(ColumnExpressionConstraint);
}

/// [Dispatch handler] Parse ClickHouse `SAMPLE BY expr` table-level sampling expression
#[inline]
pub fn parse_clickhouse_sample_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordSample));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // SAMPLE
  context.eat_next_significant_token::<ClickhouseDialect>(); // BY
  ClickhouseDialect::parse_expression(context);
  context.builder.finish_node(SampleByProperty);
}

/// [Dispatch handler] Parse ClickHouse `TTL expr` table-level TTL clause
#[inline]
pub fn parse_clickhouse_ttl_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordTtl));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // TTL
  ClickhouseDialect::parse_expression(context);
  context.builder.finish_node(TtlClause);
}

/// [Dispatch handler] Parse ClickHouse `SETTINGS key=val [, ...]` table-level settings
#[inline]
pub fn parse_clickhouse_create_table_settings(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<ClickhouseDialect>(KeywordSettings));
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // SETTINGS
  ClickhouseDialect::parse_expression(context);
  while context.eat_if::<ClickhouseDialect>(Comma) {
    ClickhouseDialect::parse_expression(context);
  }
  context.builder.finish_node(SettingsClause);
}

/// [Dispatch handler] Parse `CREATE [OR REPLACE] DICTIONARY [IF NOT EXISTS] name (col_name type ...) PRIMARY KEY col_name [SOURCE(...)] [LIFETIME(...)] [LAYOUT(...)]`
pub fn parse_clickhouse_create_dictionary(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<ClickhouseDialect>(); // CREATE
  if context.eat_if::<ClickhouseDialect>(KeywordOr) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // REPLACE
  }
  context.eat_next_significant_token::<ClickhouseDialect>(); // DICTIONARY
  if context.is_at_significant_kind::<ClickhouseDialect>(KeywordIf) {
    context.eat_next_significant_token::<ClickhouseDialect>(); // IF
    context.eat_next_significant_token::<ClickhouseDialect>(); // NOT
    context.eat_next_significant_token::<ClickhouseDialect>(); // EXISTS
  }
  ClickhouseDialect::parse_name_reference(context); // dictionary name
  // eat remaining property tokens (column list, PRIMARY KEY, SOURCE, LIFETIME, LAYOUT)
  while !context.is_at_statement_end::<ClickhouseDialect>() {
    context.eat_next_significant_token::<ClickhouseDialect>();
  }
  context.builder.finish_node(CreateDictionaryStatement);
}

/// [Dispatch handler] Parse `ON CLUSTER cluster_name` for ClickHouse distributed DDL
#[inline]
pub fn parse_clickhouse_on_cluster(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<ClickhouseDialect>(); // ON
  context.eat_next_significant_token::<ClickhouseDialect>(); // CLUSTER
  ClickhouseDialect::parse_name_reference(context);
}
