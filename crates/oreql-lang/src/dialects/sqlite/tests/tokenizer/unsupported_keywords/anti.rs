use super::*;

/// ANTI is a ClickHouse-specific join kind keyword - SQLite does not support ANTI joins
/// In SQLite, ANTI tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__anti__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "ANTI",
    r#"(Identifier "ANTI")
(Eof "")"#
  );
}
