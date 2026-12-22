use super::*;

/// TRANSIENT is a Snowflake-specific keyword for temporary-like tables - SQLite does not support it
/// In SQLite, TRANSIENT tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__transient__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "TRANSIENT",
    r#"(Identifier "TRANSIENT")
(Eof "")"#
  );
}
