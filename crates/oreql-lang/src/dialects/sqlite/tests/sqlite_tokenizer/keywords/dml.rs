use super::*;

/// Tests that SELECT is tokenized as KeywordSelect
#[test]
fn sqlite__keyword_select__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "SELECT",
    r#"(KeywordSelect "SELECT")
(Eof "")"#
  );
}

/// Tests that RETURNING is tokenized as KeywordReturning
#[test]
fn sqlite__keyword_returning__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "RETURNING",
    r#"(KeywordReturning "RETURNING")
(Eof "")"#
  );
}

/* DDL */

/// Tests that RECURSIVE is tokenized as KeywordRecursive
#[test]
fn sqlite__keyword_recursive__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "RECURSIVE",
    r#"(KeywordRecursive "RECURSIVE")
(Eof "")"#
  );
}
