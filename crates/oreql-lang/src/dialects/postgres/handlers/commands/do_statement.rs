use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse `DO [LANGUAGE lang] <code>` anonymous code block statement
/// (wired via statement dispatch)
pub fn parse_do_statement(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordDo));
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // DO
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordLanguage) {
    PostgresDialect::parse_identifier(context);
  }
  if context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::HeredocString) {
    context.eat_next_significant_token::<PostgresDialect>();
  } else if context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<PostgresDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  } else {
    PostgresDialect::parse_expression(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::DoStatement);
}
