use super::*;

/// GLOB is a SQLite-specific pattern operator - Oracle demotes it to Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
