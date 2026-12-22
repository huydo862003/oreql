use super::*;

/// RLIKE is a MySQL/Databricks regex operator - T-SQL demotes it to Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__rlike__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "RLIKE",
    r#"(Identifier "RLIKE")
(Eof "")"#
  );
}
