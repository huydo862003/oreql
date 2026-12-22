use super::*;

/// INHERITS is a PostgreSQL table inheritance clause: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__inherits__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "INHERITS",
    r#"(Identifier "INHERITS")
(Eof "")"#
  );
}
