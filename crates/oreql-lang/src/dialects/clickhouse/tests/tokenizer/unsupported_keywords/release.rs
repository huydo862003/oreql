use super::*;

/// RELEASE SAVEPOINT is not supported in ClickHouse - RELEASE tokenizes as Identifier
#[test]
fn clickhouse__tokenizer__unsupported_keywords__release__should_tokenize_as_identifier() {
  assert_token_stream!(
    ClickhouseDialect,
    "RELEASE",
    r#"(Identifier "RELEASE")
(Eof "")"#
  );
}
