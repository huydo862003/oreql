use super::*;

/// Tests that EXCLUSIVE is tokenized as KeywordExclusive
#[test]
fn sqlite__exclusive_is_keyword__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "EXCLUSIVE",
    r#"(KeywordExclusive "EXCLUSIVE")
(Eof "")"#
  );
}

/* transaction */

/// Tests that SAVEPOINT is tokenized as KeywordSavepoint
#[test]
fn sqlite__keyword_savepoint__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "SAVEPOINT",
    r#"(KeywordSavepoint "SAVEPOINT")
(Eof "")"#
  );
}

/// Tests that RELEASE is tokenized as KeywordRelease
#[test]
fn sqlite__keyword_release__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "RELEASE",
    r#"(KeywordRelease "RELEASE")
(Eof "")"#
  );
}

/// Tests that DEFERRED is tokenized as KeywordDeferred
#[test]
fn sqlite__keyword_deferred__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "DEFERRED",
    r#"(KeywordDeferred "DEFERRED")
(Eof "")"#
  );
}

/// Tests that IMMEDIATE is tokenized as KeywordImmediate
#[test]
fn sqlite__keyword_immediate__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "IMMEDIATE",
    r#"(KeywordImmediate "IMMEDIATE")
(Eof "")"#
  );
}
