use super::*;

/// VACUUM is a PostgreSQL-specific keyword: in ClickHouse it tokenizes as Identifier
#[test]
fn clickhouse__tokenizer__unsupported_keywords__vacuum__should_tokenize_as_identifier() {
  assert_token_stream!(
    ClickhouseDialect,
    "VACUUM",
    r#"(Identifier "VACUUM")
(Eof "")"#
  );
}
