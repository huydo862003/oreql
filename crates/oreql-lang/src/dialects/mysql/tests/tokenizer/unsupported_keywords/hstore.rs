use super::*;

/// HSTORE is a PostgreSQL key-value store type: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__hstore__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "HSTORE",
    r#"(Identifier "HSTORE")
(Eof "")"#
  );
}
