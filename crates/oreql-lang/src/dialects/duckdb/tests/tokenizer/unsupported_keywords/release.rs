use super::*;

/// RELEASE SAVEPOINT is not supported in DuckDB - RELEASE tokenizes as Identifier
#[test]
fn duckdb__tokenizer__unsupported_keywords__release__should_tokenize_as_identifier() {
  assert_token_stream!(
    DuckdbDialect,
    "RELEASE",
    r#"(Identifier "RELEASE")
(Eof "")"#
  );
}
