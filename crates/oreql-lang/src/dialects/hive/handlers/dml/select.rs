use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;
use crate::dialects::hive::handlers::ddl::parse_row_format_property;

/* Backbone hook implementations */

/// [Backbone hook] Parse `TRANSFORM(col [, col]) USING 'script' AS (out [, out])` as the select body
/// (called from `HiveDialect::parse_select_clause`)
pub fn parse_transform_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordTransform));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // TRANSFORM
  // input column list: (col1, col2, ...)
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_expression_list::<HiveDialect>();
  }
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordUsing);
  HiveDialect::parse_expression(context); // 'script.py'
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordAs) {
    context.eat_next_significant_token::<HiveDialect>(); // AS
    // output schema: (col1 TYPE, col2 TYPE, ...)
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::LParen) {
      context.eat_next_significant_token::<HiveDialect>(); // (
      while !matches!(
        context.next_significant_kind::<HiveDialect>(),
        OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
      ) {
        HiveDialect::parse_identifier(context);
        if !matches!(
          context.next_significant_kind::<HiveDialect>(),
          OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
        ) {
          HiveDialect::parse_data_type(context);
        }
        if !context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      context.eat_if::<HiveDialect>(OreqlSyntaxKind::RParen);
    }
  }
  // Optional ROW FORMAT clause after the AS column list
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordRowFormat) {
    parse_row_format_property(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::HiveStreamingSelectList);
}

/* Dispatch handlers */

/// [Dispatch handler] Parse `DISTRIBUTE BY expr [, expr]` (wired via `select_post_from_clauses`)
pub fn parse_distribute_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordDistributeBy)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // DISTRIBUTE BY
  HiveDialect::parse_expression(context);
  while context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
    HiveDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::DistributeByClause);
}

/// [Dispatch handler] Parse `SORT BY expr [ASC|DESC] [, expr [ASC|DESC]]` (wired via `select_post_from_clauses`)
pub fn parse_sort_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSortBy));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // SORT BY
  parse_sort_item(context);
  while context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
    parse_sort_item(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::SortByClause);
}

pub(crate) fn parse_sort_item(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  HiveDialect::parse_expression(context);
  if matches!(
    context.next_significant_kind::<HiveDialect>(),
    OreqlSyntaxKind::KeywordAsc | OreqlSyntaxKind::KeywordDesc
  ) {
    context.eat_next_significant_token::<HiveDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OrderedExpression);
}

/// [Dispatch handler] Parse `CLUSTER BY expr [, expr]` (wired via `select_post_from_clauses`)
pub fn parse_cluster_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordClusterBy));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // CLUSTER BY
  HiveDialect::parse_expression(context);
  while context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
    HiveDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ClusterByClause);
}
