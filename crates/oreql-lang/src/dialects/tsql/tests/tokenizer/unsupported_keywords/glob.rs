use super::*;

/// GLOB is a SQLite-specific pattern operator - T-SQL demotes it to Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
