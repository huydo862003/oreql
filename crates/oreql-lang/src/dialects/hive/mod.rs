use crate::OreqlSyntaxKind;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, InsertConfig, ParserContext,
  SelectConfig,
};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

/// Hive dialect
pub struct HiveDialect;

impl DialectParser for HiveDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::HIVE_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::HIVE_PARSER_CONFIG
  }

  fn parse_create_function_prefix_modifier(context: &mut ParserContext<'_>) {
    // Allow OR REPLACE (base) and also TEMPORARY (Hive-specific)
    context.parse_create_routine_prefix_modifier::<Self>(
      &Self::parser_config().create_routine_prefix_modifiers,
    );
    context.eat_if::<Self>(OreqlSyntaxKind::KeywordTemporary);
  }

  fn parse_select(context: &mut ParserContext<'_>) {
    if context.is_at_significant_kind::<Self>(OreqlSyntaxKind::KeywordFrom) {
      handlers::parse_multi_insert_statement(context);
    } else {
      context.parse_select::<Self>(&SelectConfig::from_dialect::<Self>());
    }
  }

  fn parse_insert(context: &mut ParserContext<'_>) {
    // Intercept INSERT OVERWRITE DIRECTORY '/path'
    if context.peek_nth_significant_token::<Self>(2).kind == OreqlSyntaxKind::KeywordDirectory {
      handlers::parse_insert_overwrite_directory(context);
    } else {
      context.parse_insert::<Self>(&InsertConfig::from_dialect::<Self>());
    }
  }

  fn parse_select_clause(context: &mut ParserContext<'_>) {
    context.builder.start_node();
    debug_assert!(context.is_at_significant_kind::<Self>(OreqlSyntaxKind::KeywordSelect));
    context.eat_next_significant_token::<Self>(); // SELECT
    // Optional DISTINCT / ALL modifiers
    context.parse_dispatch::<Self>(&Self::parser_config().select_clause_modifiers);
    // Hive TRANSFORM(...) USING 'script' AS (...) replaces the select list
    if context.is_at_significant_kind::<Self>(OreqlSyntaxKind::KeywordTransform) {
      handlers::parse_transform_clause(context);
    } else {
      context.builder.start_node();
      Self::parse_select_item(context);
      while context.eat_if::<Self>(OreqlSyntaxKind::Comma) {
        Self::parse_select_item(context);
      }
      context
        .builder
        .finish_node(OreqlSyntaxKind::SelectExpressionList);
    }
    context.builder.finish_node(OreqlSyntaxKind::SelectClause);
  }

  fn parse_describe_statement(context: &mut ParserContext<'_>) {
    context.builder.start_node();
    context.eat_next_significant_token::<Self>(); // DESCRIBE or DESC
    Self::parse_describe_prefix_modifier(context);
    Self::parse_name_reference(context); // table name
    // Hive allows optional column name after table: DESCRIBE t col_name
    if context
      .next_significant_kind::<Self>()
      .is_can_be_identifier_group()
    {
      Self::parse_name_reference(context);
    }
    context
      .builder
      .finish_node(OreqlSyntaxKind::DescribeStatement);
  }

  fn parse_from_clause(context: &mut ParserContext<'_>) {
    if !context.is_at_significant_kind::<Self>(OreqlSyntaxKind::KeywordFrom) {
      return;
    }
    context.builder.start_node();
    context.eat_next_significant_token::<Self>(); // FROM
    Self::parse_from_tables(context);
    context.builder.finish_node(OreqlSyntaxKind::FromClause);
    // Parse repeatable LATERAL VIEW clauses after the FROM clause
    while context.is_at_significant_kind::<Self>(OreqlSyntaxKind::KeywordLateralView) {
      handlers::parse_lateral_view_clause(context);
    }
  }
}
