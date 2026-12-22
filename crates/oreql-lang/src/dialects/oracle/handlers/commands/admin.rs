use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `SHUTDOWN [IMMEDIATE | TRANSACTIONAL | ABORT | NORMAL]`
pub fn parse_oracle_shutdown(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // SHUTDOWN
  // Consume optional shutdown mode if present and not a statement boundary
  if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Eof)
    && !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Semicolon)
  {
    context.eat_next_significant_token::<OracleDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ShutdownStatement);
}

/// [Dispatch handler] Parse Oracle `STARTUP [MOUNT | OPEN | NOMOUNT | RESTRICT | FORCE | ...]`
pub fn parse_oracle_startup(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // STARTUP
  // Consume optional startup mode if present and not a statement boundary
  if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Eof)
    && !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Semicolon)
  {
    context.eat_next_significant_token::<OracleDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::StartupStatement);
}

/// [Dispatch handler] Parse Oracle `PURGE TABLE t | PURGE RECYCLEBIN | PURGE DBA_RECYCLEBIN`
pub fn parse_oracle_purge(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // PURGE
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTable) {
    OracleDialect::parse_name_reference(context);
  } else if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordIndex) {
    OracleDialect::parse_name_reference(context);
  } else {
    // RECYCLEBIN, DBA_RECYCLEBIN, or other identifier targets
    context.eat_next_significant_token::<OracleDialect>();
  }
  context.builder.finish_node(OreqlSyntaxKind::PurgeStatement);
}

/// [Dispatch handler] Parse Oracle `RENAME old_name TO new_name`
pub fn parse_oracle_rename(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // RENAME
  OracleDialect::parse_name_reference(context);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTo);
  OracleDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleRenameStatement);
}
