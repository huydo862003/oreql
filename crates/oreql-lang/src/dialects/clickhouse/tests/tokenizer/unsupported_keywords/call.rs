use super::*;

/// CALL is not supported in ClickHouse: it tokenizes as Identifier
#[test]
fn clickhouse__tokenizer__unsupported_keywords__call__should_tokenize_as_identifier() {
  assert_token_stream!(
    ClickhouseDialect,
    "CALL",
    r#"(Identifier "CALL")
(Eof "")"#
  );
}
