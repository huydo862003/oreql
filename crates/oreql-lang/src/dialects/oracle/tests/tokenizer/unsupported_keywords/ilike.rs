use super::*;

/// ILIKE is a Postgres/DuckDB case-insensitive LIKE operator - Oracle demotes it to Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__ilike__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "ILIKE",
    r#"(Identifier "ILIKE")
(Eof "")"#
  );
}
