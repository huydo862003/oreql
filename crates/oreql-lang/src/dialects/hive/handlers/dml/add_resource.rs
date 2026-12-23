use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `ADD JAR|FILE|ARCHIVE 'resource_path'` (wired via statement dispatch)
pub fn parse_add_resource_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ADD
  context.eat_next_significant_token::<HiveDialect>(); // JAR, FILE, or ARCHIVE (identifier token)
  HiveDialect::parse_expression(context); // path string
  context
    .builder
    .finish_node(OreqlSyntaxKind::AddResourceStatement);
}
