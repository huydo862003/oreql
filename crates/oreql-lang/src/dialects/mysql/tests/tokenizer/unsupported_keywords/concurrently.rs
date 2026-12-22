use super::*;

/// CONCURRENTLY is a PostgreSQL-specific CREATE INDEX option: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__concurrently__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "CONCURRENTLY",
    r#"(Identifier "CONCURRENTLY")
(Eof "")"#
  );
}
