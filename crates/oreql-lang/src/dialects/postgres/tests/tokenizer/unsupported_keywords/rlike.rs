use super::*;

/// RLIKE is a MySQL-specific alias for REGEXP: in Postgres it tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__rlike__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "RLIKE",
    r#"(Identifier "RLIKE")
(Eof "")"#
  );
}
