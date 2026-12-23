use super::*;

/// Tests that NULL is tokenized as KeywordNull
#[test]
fn mysql__null_literal__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "NULL",
    r#"(KeywordNull "NULL")
(Eof "")"#
  );
}

/// Tests that null keyword is case insensitive
#[test]
fn mysql__null_case_insensitive__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "null",
    r#"(KeywordNull "null")
(Eof "")"#
  );
}
