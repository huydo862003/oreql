use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `INSTALL extension_name`
pub fn parse_install_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordInstall));
  context.eat_next_significant_token::<DuckdbDialect>(); // INSTALL
  // Extension name: identifier or string
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  } else {
    DuckdbDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::InstallStatement);
}

/// [Dispatch handler] Parse DuckDB `LOAD extension_name` extension load statement
pub fn parse_load_extension_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordLoad));
  context.eat_next_significant_token::<DuckdbDialect>(); // LOAD
  // Extension name: identifier or string
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  } else {
    DuckdbDialect::parse_identifier(context);
  }
  context.builder.finish_node(OreqlSyntaxKind::LoadStatement);
}
