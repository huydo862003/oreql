use crate::OreqlSyntaxKind;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext,
};

mod handlers;
mod parser_config;
mod tokenizer_config;

#[cfg(test)]
mod tests;

pub struct RedshiftDialect;

impl DialectParser for RedshiftDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    &tokenizer_config::REDSHIFT_TOKENIZER_CONFIG
  }

  fn parser_config() -> &'static DialectParserConfig<Self> {
    &parser_config::REDSHIFT_PARSER_CONFIG
  }

  /// For `GRANT ... TO NAMESPACE 'ns_id'` / `REVOKE ... FROM NAMESPACE 'ns_id'`,
  /// consume the string that follows the NAMESPACE identifier as part of the grantee
  fn parse_grant_grantee_suffix(context: &mut ParserContext<'_>) {
    if context.is_at_significant_kind::<Self>(OreqlSyntaxKind::String) {
      context.eat_next_significant_token::<Self>();
    }
  }

  fn parse_grant_target(context: &mut ParserContext<'_>) {
    // Redshift supports string ARN targets, e.g `ON 'arn:aws:iam::...'` for ASSUMEROLE
    if context.is_at_significant_kind::<Self>(OreqlSyntaxKind::String) {
      context.eat_next_significant_token::<Self>();
    } else {
      context.parse_grant_target::<Self>(&Self::parser_config().grant_target_kinds);
    }
  }
}
