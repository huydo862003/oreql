use super::*;

/// Tests that PRAGMA is tokenized as KeywordPragma
#[test]
fn sqlite__keyword_pragma__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "PRAGMA",
    r#"(KeywordPragma "PRAGMA")
(Eof "")"#
  );
}

/// Tests that ATTACH is tokenized as KeywordAttach
#[test]
fn sqlite__keyword_attach__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "ATTACH",
    r#"(KeywordAttach "ATTACH")
(Eof "")"#
  );
}

/// Tests that DETACH is tokenized as KeywordDetach
#[test]
fn sqlite__keyword_detach__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "DETACH",
    r#"(KeywordDetach "DETACH")
(Eof "")"#
  );
}

/// Tests that VACUUM is tokenized as KeywordVacuum
#[test]
fn sqlite__keyword_vacuum__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "VACUUM",
    r#"(KeywordVacuum "VACUUM")
(Eof "")"#
  );
}

/* expressions */
