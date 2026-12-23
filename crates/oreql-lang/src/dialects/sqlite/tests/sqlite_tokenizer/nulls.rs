use super::*;

/// Tests that NULL is tokenized as KeywordNull
#[test]
fn sqlite__null_literal__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "NULL",
    r#"(KeywordNull "NULL")
(Eof "")"#
  );
}

/// Tests that null keyword is case insensitive
#[test]
fn sqlite__null_case_insensitive__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "null",
    r#"(KeywordNull "null")
(Eof "")"#
  );
}
