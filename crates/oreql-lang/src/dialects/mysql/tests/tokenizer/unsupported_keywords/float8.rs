use super::*;

/// FLOAT8 is a PostgreSQL DOUBLE PRECISION alias: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__float8__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "FLOAT8",
    r#"(Identifier "FLOAT8")
(Eof "")"#
  );
}
