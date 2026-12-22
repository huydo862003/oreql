use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SparkDialect;

/// [Dispatch handler] Parse `PARTITIONED BY (col_name type [, ...])` with typed partition columns
pub fn parse_spark_partitioned_by(context: &mut ParserContext<'_>) {
  debug_assert!(matches!(
    context.next_significant_kind::<SparkDialect>(),
    KeywordPartitionedBy | KeywordPartitionedByUnderscore
  ));
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // PARTITIONED BY
  if context.eat_if::<SparkDialect>(OreqlSyntaxKind::LParen) {
    while !matches!(
      context.next_significant_kind::<SparkDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      context.parse_non_cta_column_definition::<SparkDialect>();
      if !context.eat_if::<SparkDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<SparkDialect>(OreqlSyntaxKind::RParen);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::PartitionByProperty);
}

/// [Dispatch handler] Parse `CLUSTERED BY (cols) [INTO n BUCKETS]` in CREATE TABLE
pub fn parse_spark_clustered_by(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SparkDialect>(KeywordClusteredBy));
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // CLUSTERED BY
  if context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::LParen) {
    SparkDialect::parse_atom(context); // (cols)
  }
  if context.eat_if::<SparkDialect>(KeywordInto) {
    SparkDialect::parse_expression(context); // n
    context.eat_if::<SparkDialect>(KeywordBuckets);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ClusteredByProperty);
}

/// [Dispatch handler] Parse `OPTIONS ('key' 'value' [, ...])` Spark data source options
///
/// Spark allows both `key = value` and `key value` (space-separated, no `=`) forms
pub fn parse_spark_options(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SparkDialect>(KeywordOptions));
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // OPTIONS
  if context.eat_if::<SparkDialect>(OreqlSyntaxKind::LParen) {
    while !matches!(
      context.next_significant_kind::<SparkDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      // key: identifier or string literal
      SparkDialect::parse_expression(context);
      // optional = before value
      context.eat_if::<SparkDialect>(OreqlSyntaxKind::Eq);
      // value: expression (string, number, etc.)
      if !matches!(
        context.next_significant_kind::<SparkDialect>(),
        OreqlSyntaxKind::RParen | OreqlSyntaxKind::Comma | OreqlSyntaxKind::Eof
      ) {
        SparkDialect::parse_expression(context);
      }
      if !context.eat_if::<SparkDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<SparkDialect>(OreqlSyntaxKind::RParen);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OptionsProperty);
}

/// [Dispatch handler] Parse `LOAD DATA [LOCAL] INPATH 'path' [OVERWRITE] INTO TABLE tbl [PARTITION (...)]`
pub fn parse_spark_load_data(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SparkDialect>(KeywordLoad));
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // LOAD
  context.eat_if::<SparkDialect>(KeywordData);
  context.eat_if::<SparkDialect>(KeywordLocal);
  context.eat_if::<SparkDialect>(KeywordInpath);
  SparkDialect::parse_expression(context); // path
  context.eat_if::<SparkDialect>(KeywordOverwrite);
  if context.eat_if::<SparkDialect>(KeywordInto) {
    context.eat_if::<SparkDialect>(KeywordTable);
    SparkDialect::parse_name_reference(context);
  }
  if context.is_at_significant_kind::<SparkDialect>(KeywordPartition) {
    context.eat_next_significant_token::<SparkDialect>(); // PARTITION
    if context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::LParen) {
      SparkDialect::parse_atom(context);
    }
  }
  context.builder.finish_node(OreqlSyntaxKind::LoadStatement);
}

/// [Dispatch handler] Parse `EXPORT TO 'path' SELECT ...`
pub fn parse_spark_export_to(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SparkDialect>(KeywordExport));
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // EXPORT
  context.eat_if::<SparkDialect>(KeywordTo);
  SparkDialect::parse_expression(context); // path
  if !context.is_at_statement_end::<SparkDialect>() {
    SparkDialect::parse_statement(context); // SELECT
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ExportStatement);
}
