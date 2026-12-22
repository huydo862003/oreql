use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, FromTablesConfig, ParserContext};
use crate::dialects::SparkDialect;

/// [Dispatch handler] Parse Spark `TABLESAMPLE (BUCKET b OUT OF n [ON col])` or standard sampling
#[inline]
pub fn parse_spark_tablesample(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::KeywordTableSample)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // TABLESAMPLE
  context.eat_next_significant_token::<SparkDialect>(); // (
  if context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::KeywordBucket) {
    // Bucket sampling: BUCKET b OUT OF n [ON col]
    context.builder.start_node();
    context.eat_next_significant_token::<SparkDialect>(); // BUCKET
    SparkDialect::parse_expression(context); // bucket number
    context.eat_if::<SparkDialect>(OreqlSyntaxKind::KeywordOut);
    context.eat_if::<SparkDialect>(OreqlSyntaxKind::KeywordOf);
    SparkDialect::parse_expression(context); // total buckets
    if context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::KeywordOn) {
      context.eat_next_significant_token::<SparkDialect>(); // ON
      SparkDialect::parse_name_reference(context); // column
    }
    context
      .builder
      .finish_node(OreqlSyntaxKind::BucketSampleClause);
  } else {
    // Standard sampling: expr [PERCENT|ROWS]
    SparkDialect::parse_expression(context);
    if matches!(
      context.next_significant_kind::<SparkDialect>(),
      OreqlSyntaxKind::KeywordPercent | OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordRow
    ) {
      context.eat_next_significant_token::<SparkDialect>();
    }
  }
  context.eat_if::<SparkDialect>(OreqlSyntaxKind::RParen);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableSampleClause);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableSampleExpression);
}

/// [Dispatch handler] Parse `MATCH_CONDITION expr` after ASOF JOIN ON clause (Spark 4.0+)
#[inline]
pub fn parse_spark_match_condition_clause(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::KeywordMatchCondition)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // MATCH_CONDITION
  SparkDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::MatchConditionClause);
}

/// [Dispatch handler] Parse `LATERAL VIEW [OUTER] expr alias [AS col [, col ...]]` after FROM clause
#[inline]
pub fn parse_lateral_view_clause(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::KeywordLateralView)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // LATERAL VIEW
  context.eat_if::<SparkDialect>(OreqlSyntaxKind::KeywordOuter);
  SparkDialect::parse_expression(context);
  SparkDialect::parse_identifier(context);
  if context.eat_if::<SparkDialect>(OreqlSyntaxKind::KeywordAs) {
    SparkDialect::parse_identifier(context);
    while context.eat_if::<SparkDialect>(OreqlSyntaxKind::Comma) {
      SparkDialect::parse_identifier(context);
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::LateralViewClause);
}

/// [Dispatch handler] Parse `SORT BY expr [ASC|DESC] [, expr [ASC|DESC]]` (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_sort_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::KeywordSortBy));
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // SORT BY
  parse_sort_item(context);
  while context.eat_if::<SparkDialect>(OreqlSyntaxKind::Comma) {
    parse_sort_item(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::SortByClause);
}

fn parse_sort_item(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  SparkDialect::parse_expression(context);
  if matches!(
    context.next_significant_kind::<SparkDialect>(),
    OreqlSyntaxKind::KeywordAsc | OreqlSyntaxKind::KeywordDesc
  ) {
    context.eat_next_significant_token::<SparkDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OrderedExpression);
}

/// [Dispatch handler] Parse `CLUSTER BY expr [, expr ...]` (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_cluster_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::KeywordClusterBy));
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // CLUSTER BY
  SparkDialect::parse_expression(context);
  while context.eat_if::<SparkDialect>(OreqlSyntaxKind::Comma) {
    SparkDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ClusterByClause);
}

/// [Dispatch handler] Parse `DISTRIBUTE BY expr [, expr ...]` (Spark-specific)
#[inline]
pub fn parse_distribute_by_clause(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<SparkDialect>(OreqlSyntaxKind::KeywordDistributeBy)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<SparkDialect>(); // DISTRIBUTE BY
  SparkDialect::parse_expression(context);
  while context.eat_if::<SparkDialect>(OreqlSyntaxKind::Comma) {
    SparkDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::DistributeByClause);
}

/// [Backbone handler] Parse Spark FROM tables with ASOF JOIN MATCH_CONDITION support (Spark 4.0+)
pub fn parse_spark_from_tables(context: &mut ParserContext<'_>) {
  let config = FromTablesConfig::from_dialect::<SparkDialect>();
  let join_checkpoint = context.builder.checkpoint();

  SparkDialect::parse_table_expression(context);

  loop {
    let kind = context.next_significant_kind::<SparkDialect>();

    if context.eat_if::<SparkDialect>(Comma) {
      SparkDialect::parse_table_expression(context);
      continue;
    }

    let is_join_start = kind == KeywordJoin
      || config.join_side_keywords.contains(kind)
      || config.join_kind_keywords.contains(kind)
      || config.join_method_keywords.contains(kind);

    if is_join_start {
      context.builder.start_node_at(join_checkpoint);
      loop {
        let next = context.next_significant_kind::<SparkDialect>();
        if config.join_method_keywords.contains(next)
          || config.join_side_keywords.contains(next)
          || config.join_kind_keywords.contains(next)
        {
          context.eat_next_significant_token::<SparkDialect>();
        } else {
          break;
        }
      }
      if !context.eat_if::<SparkDialect>(KeywordJoin) {
        context.eat_if::<SparkDialect>(KeywordApply);
      }
      SparkDialect::parse_table_expression(context);
      if context.is_at_significant_kind::<SparkDialect>(KeywordOn) {
        context.builder.start_node();
        context.eat_next_significant_token::<SparkDialect>(); // ON
        SparkDialect::parse_expression(context);
        context.builder.finish_node(OreqlSyntaxKind::JoinOnClause);
      } else if context.is_at_significant_kind::<SparkDialect>(KeywordUsing) {
        context.builder.start_node();
        context.eat_next_significant_token::<SparkDialect>(); // USING
        context.parse_parenthesized_column_reference_list::<SparkDialect>();
        context
          .builder
          .finish_node(OreqlSyntaxKind::JoinUsingClause);
      }
      // Spark ASOF JOIN MATCH_CONDITION expr (Spark 4.0+)
      if context.is_at_significant_kind::<SparkDialect>(KeywordMatchCondition) {
        parse_spark_match_condition_clause(context);
      }
      context.builder.finish_node(OreqlSyntaxKind::JoinExpression);
      continue;
    }

    break;
  }
}
