use super::*;

/// ASOF is a ClickHouse/DuckDB join type keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__asof__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "ASOF",
    r#"(Identifier "ASOF")
(Eof "")"#
  );
}
