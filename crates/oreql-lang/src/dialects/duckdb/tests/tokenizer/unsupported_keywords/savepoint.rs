use super::*;

/// SAVEPOINT is not supported in DuckDB: it tokenizes as Identifier
#[test]
fn duckdb__tokenizer__unsupported_keywords__savepoint__should_tokenize_as_identifier() {
  assert_token_stream!(
    DuckdbDialect,
    "SAVEPOINT",
    r#"(Identifier "SAVEPOINT")
(Eof "")"#
  );
}
