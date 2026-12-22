use super::*;

/// SQLite supports backtick-quoted identifiers
#[test]
fn sqlite__tokenizer__identifiers__backtick_quoted__should_tokenize() {
  assert_token_stream!(
    SqliteDialect,
    "`my_table`",
    r#"(Identifier "`my_table`")
(Eof "")"#
  );
}

/// SQLite supports bracket-quoted identifiers (TSQL-style)
#[test]
fn sqlite__tokenizer__identifiers__bracket_quoted__should_tokenize() {
  assert_token_stream!(
    SqliteDialect,
    "[my_table]",
    r#"(Identifier "[my_table]")
(Eof "")"#
  );
}
