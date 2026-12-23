use super::*;

/// Tests that SELECT is tokenized as KeywordSelect
#[test]
fn mysql__keyword_select__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "SELECT",
    r#"(KeywordSelect "SELECT")
(Eof "")"#
  );
}

/// Tests that RETURNING is tokenized as KeywordReturning
#[test]
fn mysql__keyword_returning__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "RETURNING",
    r#"(KeywordReturning "RETURNING")
(Eof "")"#
  );
}

/// Tests that DUPLICATE is tokenized as KeywordDuplicate
#[test]
fn mysql__keyword_duplicate__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "DUPLICATE",
    r#"(KeywordDuplicate "DUPLICATE")
(Eof "")"#
  );
}

/* DDL */
