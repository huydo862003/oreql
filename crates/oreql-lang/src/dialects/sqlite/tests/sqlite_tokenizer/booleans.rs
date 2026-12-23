use super::*;

/// Tests that TRUE is tokenized as KeywordTrue
#[test]
fn sqlite__true_literal__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "TRUE",
    r#"(KeywordTrue "TRUE")
(Eof "")"#
  );
}

/// Tests that FALSE is tokenized as KeywordFalse
#[test]
fn sqlite__false_literal__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "FALSE",
    r#"(KeywordFalse "FALSE")
(Eof "")"#
  );
}

/// Tests that boolean keywords are case insensitive
#[test]
fn sqlite__case_insensitive__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "true",
    r#"(KeywordTrue "true")
(Eof "")"#
  );
}
