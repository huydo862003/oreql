use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

use parser_config::BIGQUERY_PARSER_CONFIG;
use tokenizer_config::BIGQUERY_TOKENIZER_CONFIG;

/// BigQuery dialect
pub struct BigqueryDialect;

impl DialectParser for BigqueryDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &BIGQUERY_TOKENIZER_CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    &BIGQUERY_PARSER_CONFIG
  }

  fn parse_statement(context: &mut ParserContext<'_>) {
    // BigQuery labeled statements: `label: LOOP|WHILE|REPEAT stmts END ... label`
    let next = context.next_significant_kind::<Self>();
    let second = context.peek_nth_significant_token::<Self>(1).kind;
    if next.is_can_be_identifier_group() && second == OreqlSyntaxKind::Colon {
      handlers::parse_bigquery_labeled_statement(context);
      return;
    }
    context.parse_statement::<Self>(&Self::parser_config().statements);
  }
}
