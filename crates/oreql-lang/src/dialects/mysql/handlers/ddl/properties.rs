use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::dialects::MysqlDialect;
use crate::dialects::mysql::handlers::ddl::{
  eat_balanced_parens, parse_bounded_expr_table_property,
};

/// [Dispatch handler] Parse `AUTO_INCREMENT [=] expr` stopping before `COLLATE` (prec 95)
pub fn parse_auto_increment_property(context: &mut crate::base_dialect::ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordAutoIncrement)
  );
  parse_bounded_expr_table_property(
    context,
    OreqlSyntaxKind::AutoIncrementProperty,
  );
}

/// [Dispatch handler] Parse `ENGINE [=] expr` stopping before `COLLATE` (prec 95)
pub fn parse_engine_property(context: &mut crate::base_dialect::ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordEngine));
  parse_bounded_expr_table_property(context, OreqlSyntaxKind::EngineProperty);
}

/// [Dispatch handler] Parse `COMMENT [=] expr` stopping before `COLLATE` (prec 95)
pub fn parse_comment_property(context: &mut crate::base_dialect::ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordComment));
  parse_bounded_expr_table_property(
    context,
    OreqlSyntaxKind::CommentProperty,
  );
}

/// [Dispatch handler] Parse MySQL `PARTITION BY [LINEAR] {RANGE | LIST | HASH | KEY} ... (expr)` table property
pub fn parse_partition_by_property(context: &mut crate::base_dialect::ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordPartitionBy)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>(); // PARTITION BY

  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordLinear) {
    context.eat_next_significant_token::<MysqlDialect>();
  }

  if matches!(
    context.next_significant_kind::<MysqlDialect>(),
    OreqlSyntaxKind::KeywordRange | OreqlSyntaxKind::KeywordList
  ) {
    context.eat_next_significant_token::<MysqlDialect>();
    context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordColumns);
  } else if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordHash) {
    context.eat_next_significant_token::<MysqlDialect>();
  } else if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordKey)
    && context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordAlgorithm)
  {
    context.eat_next_significant_token::<MysqlDialect>();
    context.eat_if::<MysqlDialect>(OreqlSyntaxKind::Eq);
    MysqlDialect::parse_expression(context);
  }

  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::LParen) {
    MysqlDialect::parse_atom(context);
  } else {
    MysqlDialect::parse_expression(context);
  }

  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordPartitions) {
    context.eat_next_significant_token::<MysqlDialect>();
    MysqlDialect::parse_expression(context);
  }

  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::LParen)
    && context.peek_nth_significant_token::<MysqlDialect>(1).kind
      == OreqlSyntaxKind::KeywordPartition
  {
    eat_balanced_parens(context);
  }

  context
    .builder
    .finish_node(OreqlSyntaxKind::PartitionByProperty);
}
