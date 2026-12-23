use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Backbone hook] Parse a FROM-first Hive DML: either `FROM src SELECT ...` or multi-insert
/// `FROM src INSERT INTO t1 SELECT ... [INSERT INTO t2 SELECT ...]`
/// (called from `HiveDialect::parse_select`)
pub fn parse_multi_insert_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordFrom));
  context.builder.start_node();
  HiveDialect::parse_from_clause(context); // FROM src [LATERAL VIEW ...]

  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordInsert) {
    // multi-insert: one or more INSERT branches share the same source table
    while context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordInsert) {
      context.eat_next_significant_token::<HiveDialect>(); // INSERT
      if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordOverwrite) {
        context.eat_next_significant_token::<HiveDialect>(); // OVERWRITE
        context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
      } else {
        context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordInto);
        context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordTable);
      }
      HiveDialect::parse_name_reference(context); // target table
      if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordPartition) {
        super::super::parse_partition_spec(context);
      }
      HiveDialect::parse_select_clause(context);
      context.parse_dispatch::<HiveDialect>(&HiveDialect::parser_config().select_post_from_clauses);
    }
    context
      .builder
      .finish_node(OreqlSyntaxKind::MultiInsertStatement);
  } else {
    // Regular FROM-first SELECT: `FROM t [WHERE ...] SELECT ...` or `FROM t SELECT ...`
    let config = HiveDialect::parser_config();
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSelect) {
      HiveDialect::parse_select_clause(context);
      context.parse_dispatch::<HiveDialect>(&config.select_post_select_clauses);
      context.parse_dispatch::<HiveDialect>(&config.select_post_from_clauses);
    } else {
      context.parse_dispatch::<HiveDialect>(&config.select_post_from_clauses);
      if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSelect) {
        HiveDialect::parse_select_clause(context);
        context.parse_dispatch::<HiveDialect>(&config.select_post_select_clauses);
        context.parse_dispatch::<HiveDialect>(&config.select_post_from_clauses);
      }
    }
    context
      .builder
      .finish_node(OreqlSyntaxKind::SelectStatement);
  }
}
