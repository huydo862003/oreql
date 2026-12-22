use super::*;

/// APPLY is a T-SQL keyword for CROSS APPLY / OUTER APPLY - SQLite does not support it
/// In SQLite, APPLY tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__apply__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "APPLY",
    r#"(Identifier "APPLY")
(Eof "")"#
  );
}
