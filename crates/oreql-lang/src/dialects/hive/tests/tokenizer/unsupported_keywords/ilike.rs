use super::*;

/// ILIKE is a Postgres/DuckDB case-insensitive LIKE operator - Hive does not support it
#[test]
fn hive__tokenizer__unsupported_keywords__ilike__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "ILIKE",
    r#"(Identifier "ILIKE")
(Eof "")"#
  );
}
