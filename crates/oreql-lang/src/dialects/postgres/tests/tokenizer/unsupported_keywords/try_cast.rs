use super::*;

/// TRY_CAST is not supported in PostgreSQL: it tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__try_cast__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "TRY_CAST",
    r#"(Identifier "TRY_CAST")
(Eof "")"#
  );
}
