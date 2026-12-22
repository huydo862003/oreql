use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::DuckdbDialect;

/// [Dispatch handler] Parse DuckDB `COPY` with optional `(options)` after the path
pub fn parse_copy_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  debug_assert!(context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::KeywordCopy));
  context.eat_next_significant_token::<DuckdbDialect>(); // COPY

  // Source: table name or (SELECT ...)
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::LParen) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>(); // (
    DuckdbDialect::parse_dml_query_statement(context);
    context.expect::<DuckdbDialect>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    context
      .builder
      .finish_node(OreqlSyntaxKind::SubqueryExpression);
  } else {
    DuckdbDialect::parse_name_reference(context);
  }

  // CopyDirectionClause: TO or FROM + destination
  if !matches!(
    context.next_significant_kind::<DuckdbDialect>(),
    OreqlSyntaxKind::KeywordTo | OreqlSyntaxKind::KeywordFrom
  ) {
    context.builder.finish_node(OreqlSyntaxKind::CopyStatement);
    return;
  }
  context.builder.start_node();
  context.eat_next_significant_token::<DuckdbDialect>(); // TO / FROM
  // Destination/source: string path or table name
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::String) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>();
    context.builder.finish_node(OreqlSyntaxKind::StringLiteral);
  } else {
    DuckdbDialect::parse_name_reference(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::CopyDirectionClause);

  // CopyOptionsClause: optional (options)
  if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::LParen) {
    context.builder.start_node();
    context.eat_next_significant_token::<DuckdbDialect>(); // (
    // Parse key-value options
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
    context
      .builder
      .finish_node(OreqlSyntaxKind::CopyOptionsClause);
  }

  context.builder.finish_node(OreqlSyntaxKind::CopyStatement);
}
