use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ObjectHandlerConfig, ObjectTargetKind, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `CREATE [OR REPLACE] SECRET [IF NOT EXISTS] [name] (key value, ...)`
///
/// Note: handler receives CREATE as the first significant token (creatable_objects pattern)
pub fn parse_create_secret(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordCreate));
  context.eat_next_significant_token::<DuckdbDialect>(); // CREATE
  // Optional OR REPLACE
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordOr) {
    context.eat_next_significant_token::<DuckdbDialect>(); // OR
    context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordReplace);
  }
  context.eat_next_significant_token::<DuckdbDialect>(); // SECRET
  // Optional IF NOT EXISTS
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordIf) {
    context.eat_next_significant_token::<DuckdbDialect>(); // IF
    context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordNot);
    context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordExists);
  }
  // Optional secret name
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::Identifier) {
    DuckdbDialect::parse_identifier(context);
  }
  // Options list: (key value, ...)
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::LParen) {
    context.eat_next_significant_token::<DuckdbDialect>(); // (
    loop {
      let next = context.next_significant_kind::<DuckdbDialect>();
      if matches!(
        next,
        OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
      ) {
        break;
      }
      context.eat_next_significant_token::<DuckdbDialect>(); // key name (identifier or keyword)
      // value: identifier, string, keyword
      let val = context.next_significant_kind::<DuckdbDialect>();
      if !matches!(
        val,
        OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Comma
          | OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
      ) {
        context.eat_next_significant_token::<DuckdbDialect>(); // value
      }
      if !context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::RParen);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::DuckdbCreateSecretStatement);
}

/// [Dispatch handler] Parse `DROP SECRET [IF EXISTS] name`
///
/// Note: handler receives DROP as already-consumed by base parse_drop (drop_objects pattern)
pub fn parse_drop_secret(context: &mut ParserContext<'_>) {
  context.parse_drop_object::<DuckdbDialect>(&ObjectHandlerConfig {
    prefix: &[OreqlSyntaxKind::KeywordSecret],
    node_kind: OreqlSyntaxKind::DuckdbDropSecretStatement,
    target_kind: ObjectTargetKind::Table,
  });
}
