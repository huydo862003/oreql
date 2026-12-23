use super::*;

/// Tests that NOTHING is tokenized as KeywordNothing
#[test]
fn sqlite__keyword_nothing__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "NOTHING",
    r#"(KeywordNothing "NOTHING")
(Eof "")"#
  );
}

/// Tests that CONFLICT is tokenized as KeywordConflict
#[test]
fn sqlite__keyword_conflict__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "CONFLICT",
    r#"(KeywordConflict "CONFLICT")
(Eof "")"#
  );
}

/// Tests that REPLACE is tokenized as KeywordReplace
#[test]
fn sqlite__keyword_replace__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "REPLACE",
    r#"(KeywordReplace "REPLACE")
(Eof "")"#
  );
}

/// Tests that IGNORE is tokenized as KeywordIgnore
#[test]
fn sqlite__keyword_ignore__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "IGNORE",
    r#"(KeywordIgnore "IGNORE")
(Eof "")"#
  );
}

/// Tests that ABORT is tokenized as KeywordAbort
#[test]
fn sqlite__abort_is_keyword__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "ABORT",
    r#"(KeywordAbort "ABORT")
(Eof "")"#
  );
}

/// Tests that FAIL is tokenized as KeywordFail
#[test]
fn sqlite__fail_is_keyword__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "FAIL",
    r#"(KeywordFail "FAIL")
(Eof "")"#
  );
}
