use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DatabricksDialect;

/// [Dispatch handler] Parse `LATERAL VIEW [OUTER] expr alias [AS col [, col ...]]` after FROM clause
#[inline]
pub fn parse_lateral_view_clause(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordLateralView)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // LATERAL VIEW
  context.eat_if::<DatabricksDialect>(OreqlSyntaxKind::KeywordOuter);
  DatabricksDialect::parse_expression(context);
  DatabricksDialect::parse_identifier(context);
  if context.eat_if::<DatabricksDialect>(OreqlSyntaxKind::KeywordAs) {
    DatabricksDialect::parse_identifier(context);
    while context.eat_if::<DatabricksDialect>(OreqlSyntaxKind::Comma) {
      DatabricksDialect::parse_identifier(context);
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::LateralViewClause);
}

/// [Dispatch handler] Parse `VERSION AS OF expr` table expression postfix (Databricks Delta time travel)
#[inline]
pub fn parse_databricks_time_travel_version_as_of(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordVersion));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // VERSION
  context.eat_next_significant_token::<DatabricksDialect>(); // AS
  context.eat_next_significant_token::<DatabricksDialect>(); // OF
  DatabricksDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TimeTravelClause);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TimeTravelExpression);
}

/// [Dispatch handler] Parse `AS OF [TIMESTAMP] expr` table expression postfix (Databricks Delta time travel)
#[inline]
pub fn parse_databricks_time_travel_as_of(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordAs));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // AS
  context.eat_next_significant_token::<DatabricksDialect>(); // OF
  // Optional TIMESTAMP keyword
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordTimestamp) {
    context.eat_next_significant_token::<DatabricksDialect>(); // TIMESTAMP
  }
  DatabricksDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TimeTravelClause);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TimeTravelExpression);
}

/// [Dispatch handler] Parse `@version_id` table expression postfix (Databricks Delta time travel @)
#[inline]
pub fn parse_databricks_time_travel_at(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::At));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // @
  DatabricksDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TimeTravelClause);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TimeTravelExpression);
}

/// [Dispatch handler] Parse `MATCH_RECOGNIZE (...)` table expression postfix (Databricks)
#[inline]
pub fn parse_databricks_match_recognize(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordMatchRecognize));
  context.eat_next_significant_token::<DatabricksDialect>(); // MATCH_RECOGNIZE
  if context.eat_if::<DatabricksDialect>(OreqlSyntaxKind::LParen) {
    let mut depth = 1usize;
    while depth > 0 && context.next_significant_kind::<DatabricksDialect>() != OreqlSyntaxKind::Eof
    {
      let next_kind = context.next_significant_kind::<DatabricksDialect>();
      if next_kind == OreqlSyntaxKind::LParen {
        depth += 1;
      } else if next_kind == OreqlSyntaxKind::RParen {
        depth -= 1;
      }
      context.eat_next_significant_token::<DatabricksDialect>();
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MatchRecognizeExpression);
}

/// [Dispatch handler] Parse `BIN BY col BUCKETS n` (Databricks time series, wired via `select_post_from_clauses`)
#[inline]
pub fn parse_bin_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<DatabricksDialect>(KeywordBinBy));
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // BIN BY
  DatabricksDialect::parse_expression(context);
  if context.is_at_significant_kind::<DatabricksDialect>(KeywordBuckets) {
    context.eat_next_significant_token::<DatabricksDialect>(); // BUCKETS
    DatabricksDialect::parse_expression(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::BinByClause);
}

/// [Dispatch handler] Parse `CLUSTER BY expr [, expr ...]` (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_cluster_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<DatabricksDialect>(OreqlSyntaxKind::KeywordClusterBy)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<DatabricksDialect>(); // CLUSTER BY
  DatabricksDialect::parse_expression(context);
  while context.eat_if::<DatabricksDialect>(OreqlSyntaxKind::Comma) {
    DatabricksDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ClusterByClause);
}
