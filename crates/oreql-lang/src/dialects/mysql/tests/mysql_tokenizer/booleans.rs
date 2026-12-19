use super::*;

/// Tests that TRUE is tokenized as KeywordTrue
#[test]
fn mysql__true_literal() {
  assert_token_stream!(
    MysqlDialect,
    "TRUE",
    r#"(KeywordTrue "TRUE")
(Eof "")"#
  );
}

/// Tests that FALSE is tokenized as KeywordFalse
#[test]
fn mysql__false_literal() {
  assert_token_stream!(
    MysqlDialect,
    "FALSE",
    r#"(KeywordFalse "FALSE")
(Eof "")"#
  );
}

/// Tests that boolean keywords are case insensitive
#[test]
fn mysql__case_insensitive() {
  assert_token_stream!(
    MysqlDialect,
    "true",
    r#"(KeywordTrue "true")
(Eof "")"#
  );
}
