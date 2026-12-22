use super::*;

/// STRAIGHT_JOIN is a MySQL-specific optimizer hint for JOIN - SQLite does not support it
/// In SQLite, STRAIGHT_JOIN tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__straight_join__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "STRAIGHT_JOIN",
    r#"(Identifier "STRAIGHT_JOIN")
(Eof "")"#
  );
}
