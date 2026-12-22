use super::*;

/// COPY is a PostgreSQL/DuckDB command: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__copy__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "COPY",
    r#"(Identifier "COPY")
(Eof "")"#
  );
}
