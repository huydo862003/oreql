use super::*;

/// GLOB is a SQLite-specific pattern operator: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
