use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse `CREATE GROUP name [WITH USER user, ...]` (cursor at CREATE)
pub fn parse_redshift_create_group(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordCreate));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // CREATE
  context.eat_next_significant_token::<RedshiftDialect>(); // GROUP
  RedshiftDialect::parse_name_reference(context);
  while !context.is_at_statement_end::<RedshiftDialect>() {
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context.builder.finish_node(CreateGroupStatement);
}
