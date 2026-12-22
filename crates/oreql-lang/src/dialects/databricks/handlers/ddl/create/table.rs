use crate::OreqlSyntaxKind;
use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DatabricksDialect;

/// [Dispatch handler] Parse `CLUSTERED BY (cols) [INTO n BUCKETS]` in CREATE TABLE
pub fn parse_databricks_create_table_clustered_by(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordClusteredBy)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // CLUSTERED BY
  if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::LParen) {
    DatabricksDialect::parse_atom(context); // (cols)
  }
  if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordInto) {
    context.eat_next_significant_token::<DatabricksDialect>(); // INTO
    DatabricksDialect::parse_expression(context); // n
    if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordBuckets) {
      context.eat_next_significant_token::<DatabricksDialect>(); // BUCKETS
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ClusteredByProperty);
}

/// [Dispatch handler] Parse `COLLATE 'collation_name'` column constraint in CREATE TABLE
pub fn parse_databricks_column_collate(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordCollate)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // COLLATE
  DatabricksDialect::parse_expression(context); // collation name or string
  context
    .builder
    .finish_node(OreqlSyntaxKind::CollateConstraint);
}

/// [Dispatch handler] Parse `MASK mask_func [USING COLUMNS (col, ...)]` column constraint
pub fn parse_databricks_column_mask(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordMask));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // MASK
  DatabricksDialect::parse_identifier(context); // mask_func
  context.builder.finish_node(OreqlSyntaxKind::MaskConstraint);
}

/// [Dispatch handler] Parse `WITH ROW FILTER func ON (cols)` table property
pub fn parse_databricks_create_table_row_filter(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordWith));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // WITH
  context.eat_next_significant_token::<DatabricksDialect>(); // ROW
  context.eat_next_significant_token::<DatabricksDialect>(); // FILTER
  DatabricksDialect::parse_identifier(context); // func_name
  if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordOn) {
    context.eat_next_significant_token::<DatabricksDialect>(); // ON
    if context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::LParen) {
      DatabricksDialect::parse_atom(context); // (cols)
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::RowFilterProperty);
}

/// [Dispatch handler] Parse `PARTITIONED BY (col_name type [, ...])` with typed partition columns
pub fn parse_databricks_partitioned_by(context: &mut ParserContext<'_>) {
  debug_assert!(matches!(
    context.next_significant_kind::<DatabricksDialect>(),
    OreqlSyntaxKind::KeywordPartitionedBy | OreqlSyntaxKind::KeywordPartitionedByUnderscore
  ));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // PARTITIONED BY
  if context.eat_if::<DatabricksDialect>(OreqlSyntaxKind::LParen) {
    while !matches!(
      context.next_significant_kind::<DatabricksDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      context.parse_non_cta_column_definition::<DatabricksDialect>();
      if !context.eat_if::<DatabricksDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<DatabricksDialect>(OreqlSyntaxKind::RParen);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::PartitionByProperty);
}

/// [Dispatch handler] Parse `RETURN expr` as SQL UDF body in CREATE FUNCTION
pub fn parse_databricks_fn_return(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordReturn));
  context.eat_next_significant_token::<DatabricksDialect>(); // RETURN
  DatabricksDialect::parse_expression(context);
}

/// [Dispatch handler] Parse `USING JAR|FILE|ARCHIVE 'path' [, ...]` in CREATE FUNCTION
pub fn parse_databricks_fn_using(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordUsing));
  context.eat_next_significant_token::<DatabricksDialect>(); // USING
  loop {
    // resource type: JAR, FILE, or ARCHIVE (tokenized as Identifier)
    context.eat_next_significant_token::<DatabricksDialect>();
    // resource path: string literal
    DatabricksDialect::parse_expression(context);
    if !context.eat_if::<DatabricksDialect>(Comma) {
      break;
    }
  }
}
