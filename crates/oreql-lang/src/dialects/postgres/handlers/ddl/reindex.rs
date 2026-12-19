use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// `REINDEX [INDEX|TABLE|SCHEMA|DATABASE|SYSTEM] [CONCURRENTLY] [name]`
pub fn parse_reindex_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // REINDEX
  // Optional parenthesized options
  if context.eat_if::<PostgresDialect>(OreqlSyntaxKind::LParen) {
    while !context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::RParen)
      && !context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::Eof)
    {
      context.eat_next_significant_token::<PostgresDialect>();
    }
    context.eat_if::<PostgresDialect>(OreqlSyntaxKind::RParen);
  }
  if !(context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordIndex)
    || context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordTable)
    || context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordSchema)
    || context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordDatabase))
  {
    context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordSystem);
  }
  // Optional CONCURRENTLY
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordConcurrently);
  // Optional name
  let kind = context.next_significant_kind::<PostgresDialect>();
  if !matches!(
    kind,
    OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
  ) {
    PostgresDialect::parse_table_reference(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ReindexStatement);
}
