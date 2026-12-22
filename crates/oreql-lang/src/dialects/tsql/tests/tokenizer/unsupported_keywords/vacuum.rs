use super::*;

/// VACUUM is a PostgreSQL/SQLite maintenance command - T-SQL tokenizes it as Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__vacuum__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "VACUUM",
    r#"(Identifier "VACUUM")
(Eof "")"#
  );
}
