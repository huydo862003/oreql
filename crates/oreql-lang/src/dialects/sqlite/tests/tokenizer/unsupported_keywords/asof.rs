use super::*;

/// ASOF is a ClickHouse-specific join method keyword - SQLite does not support ASOF joins
/// In SQLite, ASOF tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__asof__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "ASOF",
    r#"(Identifier "ASOF")
(Eof "")"#
  );
}
