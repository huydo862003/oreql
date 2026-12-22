use super::*;

/// TRANSIENT is a Snowflake-specific keyword for temporary-like tables - PostgreSQL does not support it
/// In PostgreSQL, TRANSIENT tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__transient__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "TRANSIENT",
    r#"(Identifier "TRANSIENT")
(Eof "")"#
  );
}
