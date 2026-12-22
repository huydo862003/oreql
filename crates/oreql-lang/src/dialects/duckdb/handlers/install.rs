use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// Parse `INSTALL extension_name`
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

/// Override LOAD to also handle bare `LOAD extension_name`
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

/// Parse `CHECKPOINT [database_name]`
pub fn parse_checkpoint_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(
    context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordCheckpoint)
  );
  context.eat_next_significant_token::<DuckdbDialect>(); // CHECKPOINT
  // Optional database name
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::Identifier) {
    DuckdbDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CheckpointStatement);
}

/// Parse `RESET setting_name`
pub fn parse_reset_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordReset));
  context.eat_next_significant_token::<DuckdbDialect>(); // RESET
  DuckdbDialect::parse_identifier(context);
  context.builder.finish_node(OreqlSyntaxKind::ResetStatement);
}

/// Parse `EXPORT DATABASE 'path' [WITH (options)]`
pub fn parse_export_database_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordExport));
  context.eat_next_significant_token::<DuckdbDialect>(); // EXPORT
  context.eat_next_significant_token::<DuckdbDialect>(); // DATABASE
  // Path string
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ExportDatabaseStatement);
}

/// Parse `IMPORT DATABASE 'path'`
pub fn parse_import_database_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordImport));
  context.eat_next_significant_token::<DuckdbDialect>(); // IMPORT
  context.eat_next_significant_token::<DuckdbDialect>(); // DATABASE
  // Path string
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ImportDatabaseStatement);
}
