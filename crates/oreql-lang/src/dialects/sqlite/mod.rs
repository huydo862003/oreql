mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

use crate::{
  OreqlSyntaxKind,
  base_dialect::{
    DialectParser, DialectParserConfig, DialectTokenizerConfig, ExpressionConfig, ParserContext,
  },
  dialects::sqlite::{
    parser_config::SQLITE_PARSER_CONFIG, tokenizer_config::SQLITE_TOKENIZER_CONFIG,
  },
};

/// Sqlite dialect
pub struct SqliteDialect;

impl DialectParser for SqliteDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &SQLITE_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &SQLITE_PARSER_CONFIG
  }

  fn parse_commit(context: &mut ParserContext<'_>) {
    context.builder.start_node();
    debug_assert!(matches!(
      context.next_significant_kind::<Self>(),
      OreqlSyntaxKind::KeywordCommit | OreqlSyntaxKind::KeywordEnd
    ));
    context.eat_next_significant_token::<Self>(); // COMMIT or END
    // Optional TRANSACTION or WORK filler
    if matches!(
      context.next_significant_kind::<Self>(),
      OreqlSyntaxKind::KeywordTransaction | OreqlSyntaxKind::KeywordWork
    ) {
      context.eat_next_significant_token::<Self>();
    }
    Self::parse_commit_post_keyword(context);
    context
      .builder
      .finish_node(OreqlSyntaxKind::CommitStatement);
  }

  fn parse_create_table_post_schema(context: &mut ParserContext<'_>) {
    let properties = &Self::parser_config().create_table_post_schema_properties;
    if properties.match_prefix::<Self>(context).is_none() {
      return;
    }
    loop {
      context.parse_repeatable_dispatch::<Self>(properties);
      if context.is_at_significant_kind::<Self>(OreqlSyntaxKind::Comma) {
        let after_comma = context.get_token_index_of_nth_significant::<Self>(1);
        if properties
          .match_prefix_from::<Self>(context, after_comma)
          .is_some()
        {
          context.eat_next_significant_token::<Self>();
          continue;
        }
      }
      break;
    }
  }

  fn parse_explain_prefix_modifier(context: &mut ParserContext<'_>) {
    // SQLite: EXPLAIN QUERY PLAN
    if context.is_at_significant_kind::<Self>(OreqlSyntaxKind::KeywordQuery) {
      context.eat_next_significant_token::<Self>(); // QUERY
      if context.is_at_significant_kind::<Self>(OreqlSyntaxKind::KeywordPlan) {
        context.eat_next_significant_token::<Self>(); // PLAN
      }
    }
  }

  fn parse_pragma_statement(context: &mut ParserContext<'_>) {
    context.builder.start_node();
    debug_assert!(context.is_at_significant_kind::<Self>(OreqlSyntaxKind::KeywordPragma));
    context.eat_next_significant_token::<Self>(); // PRAGMA
    let kind = context.next_significant_kind::<Self>();
    if !matches!(
      kind,
      OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
    ) {
      let expr_config = ExpressionConfig::from_dialect::<Self>();
      context.parse_expression_binding_power::<Self>(&expr_config, 41);
      if context.eat_if::<Self>(OreqlSyntaxKind::Eq) {
        Self::parse_expression(context);
      }
    }
    context
      .builder
      .finish_node(OreqlSyntaxKind::PragmaStatement);
  }
}
