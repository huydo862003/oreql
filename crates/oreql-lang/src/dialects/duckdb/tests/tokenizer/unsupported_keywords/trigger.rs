use super::*;

/// TRIGGER has no parser support in DuckDB: it tokenizes as Identifier
#[test]
fn duckdb__tokenizer__unsupported_keywords__trigger__should_tokenize_as_identifier() {
  assert_token_stream!(
    DuckdbDialect,
    "TRIGGER",
    r#"(Identifier "TRIGGER")
(Eof "")"#
  );
}
