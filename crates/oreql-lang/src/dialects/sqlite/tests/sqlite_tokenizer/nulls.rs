use super::*;

/// Tests that NULL is tokenized as KeywordNull
#[test]
fn sqlite__null_literal() {
  assert_token_stream!(
    SqliteDialect,
    "NULL",
    r#"(KeywordNull "NULL")
(Eof "")"#
  );
}

/// Tests that null keyword is case insensitive
#[test]
fn sqlite__null_case_insensitive() {
  assert_token_stream!(
    SqliteDialect,
    "null",
    r#"(KeywordNull "null")
(Eof "")"#
  );
}
