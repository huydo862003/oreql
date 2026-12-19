use super::*;

/// Tests that NULL is tokenized as KeywordNull
#[test]
fn mysql__null_literal() {
  assert_token_stream!(
    MysqlDialect,
    "NULL",
    r#"(KeywordNull "NULL")
(Eof "")"#
  );
}

/// Tests that null keyword is case insensitive
#[test]
fn mysql__null_case_insensitive() {
  assert_token_stream!(
    MysqlDialect,
    "null",
    r#"(KeywordNull "null")
(Eof "")"#
  );
}
