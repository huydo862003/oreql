use super::*;

/// ILIKE is a Postgres/DuckDB case-insensitive LIKE operator - T-SQL demotes it to Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__ilike__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "ILIKE",
    r#"(Identifier "ILIKE")
(Eof "")"#
  );
}
