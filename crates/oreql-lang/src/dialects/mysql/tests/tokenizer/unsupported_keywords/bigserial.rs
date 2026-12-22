use super::*;

/// BIGSERIAL is a PostgreSQL serial type: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__bigserial__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "BIGSERIAL",
    r#"(Identifier "BIGSERIAL")
(Eof "")"#
  );
}
