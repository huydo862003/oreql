use super::*;

/// PRAGMA is a SQLite-specific keyword: in ClickHouse it tokenizes as Identifier
#[test]
fn clickhouse__tokenizer__unsupported_keywords__pragma__should_tokenize_as_identifier() {
  assert_token_stream!(
    ClickhouseDialect,
    "PRAGMA",
    r#"(Identifier "PRAGMA")
(Eof "")"#
  );
}
