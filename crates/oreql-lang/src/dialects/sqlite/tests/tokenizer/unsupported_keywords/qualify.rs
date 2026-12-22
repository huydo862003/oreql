use super::*;

/// QUALIFY is a Snowflake/BigQuery/DuckDB-specific filter clause - SQLite does not support it
/// In SQLite, QUALIFY tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__qualify__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "QUALIFY",
    r#"(Identifier "QUALIFY")
(Eof "")"#
  );
}
