use super::*;

/// INHERIT is a PostgreSQL role attribute: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__inherit__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "INHERIT",
    r#"(Identifier "INHERIT")
(Eof "")"#
  );
}
