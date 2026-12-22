use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, InsertConfig, ParserContext};
use crate::dialects::trino::TrinoDialect;

/// [Dispatch handler] Parse Trino `INSERT INTO t @ branch SELECT ...` (Iceberg branch syntax)
pub fn parse_insert(context: &mut ParserContext<'_>) {
  let config = InsertConfig::from_dialect::<TrinoDialect>();
  let checkpoint = context.builder.checkpoint();
  context.builder.start_node_at(checkpoint);
  debug_assert!(matches!(
    context.next_significant_kind::<TrinoDialect>(),
    OreqlSyntaxKind::KeywordInsert | OreqlSyntaxKind::KeywordReplace
  ));
  context.eat_next_significant_token::<TrinoDialect>(); // INSERT
  context.parse_dispatch::<TrinoDialect>(config.modifiers);

  // Target table and optional column list (IntoClause)
  context.builder.start_node();
  if !context.is_at_significant_kind::<TrinoDialect>(OreqlSyntaxKind::KeywordInto)
    && context.peek_nth_significant_token::<TrinoDialect>(1).kind == OreqlSyntaxKind::KeywordInto
  {
    context.synchronize_until::<TrinoDialect>(
      crate::OreqlDiagnosticKind::UnexpectedToken,
      |kind| kind == OreqlSyntaxKind::KeywordInto,
    );
  }
  context.eat_if::<TrinoDialect>(OreqlSyntaxKind::KeywordInto);
  context.parse_table_target::<TrinoDialect>();
  // Optional `@ branch` Iceberg branch reference
  if context.is_at_significant_kind::<TrinoDialect>(OreqlSyntaxKind::At) {
    context.builder.start_node();
    context.eat_next_significant_token::<TrinoDialect>(); // @
    TrinoDialect::parse_identifier(context); // branch name
    context
      .builder
      .finish_node(OreqlSyntaxKind::IcebergBranchClause);
  }
  // Distinguish column list `(a, b)` from parenthesized query `(SELECT ...)`
  if context.is_at_significant_kind::<TrinoDialect>(OreqlSyntaxKind::LParen) {
    let after_paren = context.get_token_index_of_nth_significant::<TrinoDialect>(1);
    let inner_kind = context.peek_nth_token::<TrinoDialect>(after_paren).kind;
    if !matches!(
      inner_kind,
      OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith
    ) {
      context.parse_parenthesized_column_reference_list::<TrinoDialect>();
    }
  }
  context.builder.finish_node(OreqlSyntaxKind::IntoClause);

  context.parse_dispatch::<TrinoDialect>(config.pre_body_clauses);

  if let Some((entry, matched_count)) = config.body_clauses.match_prefix::<TrinoDialect>(context) {
    if let Some(parse_fn) = entry.parse_fn {
      parse_fn(context);
    } else {
      for _ in 0..matched_count {
        context.eat_next_significant_token::<TrinoDialect>();
      }
    }
  } else {
    let peek = context.peek_next_significant_token::<TrinoDialect>();
    let start = peek.string.start_byte_offset;
    let end = peek.string.end_byte_offset;
    context.emit_error(
      crate::OreqlDiagnosticKind::ExpectedOneOf {
        expected: "VALUES, SELECT, or SET",
      },
      start,
      end,
    );
  }

  context.parse_dispatch::<TrinoDialect>(config.post_body_clauses);
  context.synchronize_statement_trailing_tokens::<TrinoDialect>();
  context
    .builder
    .finish_node(OreqlSyntaxKind::InsertStatement);
}
