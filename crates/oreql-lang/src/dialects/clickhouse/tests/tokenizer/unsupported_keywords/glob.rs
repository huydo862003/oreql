use super::*;

/// GLOB is a SQLite-specific pattern operator: in ClickHouse it tokenizes as Identifier
#[test]
fn clickhouse__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    ClickhouseDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
