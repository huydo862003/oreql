use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse `DROP GROUP [IF EXISTS] name`
/// (cursor at GROUP, outer DROP node started by `parse_drop`)
pub fn parse_redshift_drop_group(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(KeywordGroupOf));
  context.eat_next_significant_token::<RedshiftDialect>(); // GROUP
  RedshiftDialect::parse_drop_postfix_modifier(context);
  RedshiftDialect::parse_name_reference(context);
  context.builder.finish_node(DropGroupStatement);
}
