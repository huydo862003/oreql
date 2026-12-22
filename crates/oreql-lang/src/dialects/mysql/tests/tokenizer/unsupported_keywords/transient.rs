use super::*;

/// TRANSIENT is a Snowflake-specific keyword for temporary-like tables - MySQL does not support it
/// In MySQL, TRANSIENT tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__transient__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "TRANSIENT",
    r#"(Identifier "TRANSIENT")
(Eof "")"#
  );
}
