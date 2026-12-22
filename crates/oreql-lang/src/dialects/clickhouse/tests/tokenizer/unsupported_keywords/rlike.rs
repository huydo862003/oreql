use super::*;

/// RLIKE is a MySQL/Databricks regex operator: in ClickHouse it tokenizes as Identifier
#[test]
fn clickhouse__tokenizer__unsupported_keywords__rlike__should_tokenize_as_identifier() {
  assert_token_stream!(
    ClickhouseDialect,
    "RLIKE",
    r#"(Identifier "RLIKE")
(Eof "")"#
  );
}
