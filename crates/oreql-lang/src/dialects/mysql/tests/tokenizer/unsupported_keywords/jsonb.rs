use super::*;

/// JSONB is a PostgreSQL binary JSON type: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__jsonb__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "JSONB",
    r#"(Identifier "JSONB")
(Eof "")"#
  );
}
