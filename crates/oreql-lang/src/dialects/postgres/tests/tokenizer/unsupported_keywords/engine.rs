use super::*;

/// ENGINE is a MySQL-specific keyword - Postgres tokenizes it as an identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__engine__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "ENGINE",
    r#"(Identifier "ENGINE")
(Eof "")"#
  );
}
