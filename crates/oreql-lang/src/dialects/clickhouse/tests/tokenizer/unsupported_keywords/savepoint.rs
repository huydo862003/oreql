use super::*;

/// SAVEPOINT is not supported in ClickHouse: it tokenizes as Identifier
#[test]
fn clickhouse__tokenizer__unsupported_keywords__savepoint__should_tokenize_as_identifier() {
  assert_token_stream!(
    ClickhouseDialect,
    "SAVEPOINT",
    r#"(Identifier "SAVEPOINT")
(Eof "")"#
  );
}
