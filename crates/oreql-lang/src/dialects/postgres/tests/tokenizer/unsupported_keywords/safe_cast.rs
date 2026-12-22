use super::*;

/// SAFE_CAST is not supported in PostgreSQL: it tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__safe_cast__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "SAFE_CAST",
    r#"(Identifier "SAFE_CAST")
(Eof "")"#
  );
}
