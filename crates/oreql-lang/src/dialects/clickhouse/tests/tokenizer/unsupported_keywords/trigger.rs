use super::*;

/// TRIGGER is a SQL trigger keyword - ClickHouse has no trigger support, so it tokenizes as Identifier
#[test]
fn clickhouse__tokenizer__unsupported_keywords__trigger__should_tokenize_as_identifier() {
  assert_token_stream!(
    ClickhouseDialect,
    "TRIGGER",
    r#"(Identifier "TRIGGER")
(Eof "")"#
  );
}
