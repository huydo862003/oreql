use super::*;

/// INET is a PostgreSQL network address type: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__inet__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "INET",
    r#"(Identifier "INET")
(Eof "")"#
  );
}
