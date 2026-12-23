use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse `ATTACH [DATABASE] [IF NOT EXISTS] 'path' [AS alias] [(options)]`
/// (wired via statement dispatch table)
pub fn parse_attach_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordAttach));
  context.eat_next_significant_token::<DuckdbDialect>(); // ATTACH
  context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordDatabase);
  // Optional IF NOT EXISTS
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordIf) {
    context.eat_next_significant_token::<DuckdbDialect>(); // IF
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::KeywordNot,
      OreqlDiagnosticKind::ExpectedToken { expected: "NOT" },
    );
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::KeywordExists,
      OreqlDiagnosticKind::ExpectedToken { expected: "EXISTS" },
    );
  }
  // Path: string literal
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  } else {
    DuckdbDialect::parse_name_reference(context);
  }
  // Optional AS alias
  if context.eat_if::<DuckdbDialect>(OreqlSyntaxKind::KeywordAs) {
    DuckdbDialect::parse_identifier(context);
  }
  // Optional options: (READ_ONLY, TYPE 'type', etc.)
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::LParen) {
    context.eat_next_significant_token::<DuckdbDialect>(); // (
    while !matches!(
      context.next_significant_kind::<DuckdbDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon
    ) {
      context.eat_next_significant_token::<DuckdbDialect>();
    }
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AttachStatement);
}
