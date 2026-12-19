use super::*;

/// Tests that CALL is tokenized as KeywordCall
#[test]
fn mysql__keyword_call() {
  assert_token_stream!(
    MysqlDialect,
    "CALL",
    r#"(KeywordCall "CALL")
(Eof "")"#
  );
}

/// Tests that KILL is tokenized as KeywordKill
#[test]
fn mysql__keyword_kill() {
  assert_token_stream!(
    MysqlDialect,
    "KILL",
    r#"(KeywordKill "KILL")
(Eof "")"#
  );
}

/// Tests that SHOW is tokenized as KeywordShow
#[test]
fn mysql__keyword_show() {
  assert_token_stream!(
    MysqlDialect,
    "SHOW",
    r#"(KeywordShow "SHOW")
(Eof "")"#
  );
}

/* transaction */

/// Tests that RECURSIVE is tokenized as KeywordRecursive
#[test]
fn mysql__keyword_recursive() {
  assert_token_stream!(
    MysqlDialect,
    "RECURSIVE",
    r#"(KeywordRecursive "RECURSIVE")
(Eof "")"#
  );
}
