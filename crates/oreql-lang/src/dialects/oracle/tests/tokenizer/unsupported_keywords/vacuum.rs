use super::*;

/// VACUUM is a PostgreSQL/SQLite maintenance command - Oracle tokenizes it as Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__vacuum__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "VACUUM",
    r#"(Identifier "VACUUM")
(Eof "")"#
  );
}
