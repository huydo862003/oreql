use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse COPY post-target `[WITH] (option, ...)` clause (wired via `copy_post_target_clauses`)
pub fn parse_copy_options(context: &mut ParserContext<'_>) {
  debug_assert!(matches!(
    context.next_significant_kind::<PostgresDialect>(),
    OreqlSyntaxKind::KeywordWith | OreqlSyntaxKind::LParen
  ));
  context.builder.start_node();
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordWith);
  parse_parenthesized_options(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CopyOptionsClause);
}

/// [Backbone hook] Consume balanced parenthesized options, e.g `(FORMAT csv, FORCE_QUOTE (col1, col2))`
pub fn parse_parenthesized_options(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::LParen));
  context.eat_next_significant_token::<PostgresDialect>(); // (
  let mut depth: usize = 1;
  while depth > 0 {
    let kind = context.next_significant_kind::<PostgresDialect>();
    if matches!(
      kind,
      OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
    ) {
      break;
    }
    if kind == OreqlSyntaxKind::LParen {
      depth += 1;
    } else if kind == OreqlSyntaxKind::RParen {
      depth -= 1;
      if depth == 0 {
        break;
      }
    }
    context.eat_next_significant_token::<PostgresDialect>();
  }
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
}
