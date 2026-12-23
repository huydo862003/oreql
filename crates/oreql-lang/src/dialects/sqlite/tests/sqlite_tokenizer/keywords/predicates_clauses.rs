use super::*;

/// Tests that GLOB is tokenized as KeywordGlob
#[test]
fn sqlite__keyword_glob__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "GLOB",
    r#"(KeywordGlob "GLOB")
(Eof "")"#
  );
}

/// Tests that ISNULL is tokenized as KeywordIsnull
#[test]
fn sqlite__keyword_isnull__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "ISNULL",
    r#"(KeywordIsnull "ISNULL")
(Eof "")"#
  );
}

/// Tests that NOTNULL is tokenized as KeywordNotnull
#[test]
fn sqlite__keyword_notnull__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "NOTNULL",
    r#"(KeywordNotnull "NOTNULL")
(Eof "")"#
  );
}

/// Tests that INDEXED BY is tokenized as a single KeywordIndexedBy token
#[test]
fn sqlite__keyword_indexed_by__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "INDEXED BY",
    r#"(KeywordIndexedBy "INDEXED BY")
(Eof "")"#
  );
}

/* conflict and trigger */

/// Tests that INSTEAD is tokenized as KeywordInstead
#[test]
fn sqlite__keyword_instead__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "INSTEAD",
    r#"(KeywordInstead "INSTEAD")
(Eof "")"#
  );
}
