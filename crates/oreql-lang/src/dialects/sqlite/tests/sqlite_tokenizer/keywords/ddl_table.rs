use super::*;

/// Tests that AUTOINCREMENT is tokenized as KeywordAutoIncrement
#[test]
fn sqlite__keyword_autoincrement() {
  assert_token_stream!(
    SqliteDialect,
    "AUTOINCREMENT",
    r#"(KeywordAutoIncrement "AUTOINCREMENT")
(Eof "")"#
  );
}

/// Tests that ROWID is tokenized as KeywordRowid
#[test]
fn sqlite__keyword_rowid() {
  assert_token_stream!(
    SqliteDialect,
    "ROWID",
    r#"(KeywordRowid "ROWID")
(Eof "")"#
  );
}

/// Tests that STRICT is tokenized as KeywordStrict
#[test]
fn sqlite__keyword_strict() {
  assert_token_stream!(
    SqliteDialect,
    "STRICT",
    r#"(KeywordStrict "STRICT")
(Eof "")"#
  );
}

/// Tests that WITHOUT is tokenized as KeywordWithout
#[test]
fn sqlite__keyword_without() {
  assert_token_stream!(
    SqliteDialect,
    "WITHOUT",
    r#"(KeywordWithout "WITHOUT")
(Eof "")"#
  );
}

/// Tests that VIRTUAL is tokenized as KeywordVirtual
#[test]
fn sqlite__keyword_virtual() {
  assert_token_stream!(
    SqliteDialect,
    "VIRTUAL",
    r#"(KeywordVirtual "VIRTUAL")
(Eof "")"#
  );
}

/* commands */
