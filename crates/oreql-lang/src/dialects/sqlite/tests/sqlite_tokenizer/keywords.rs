use super::*;

/* DML */

/// Tests that SELECT is tokenized as KeywordSelect
#[test]
fn keyword_select() {
  assert_token_stream!(
    SqliteDialect,
    "SELECT",
    r#"(KeywordSelect "SELECT")
(Eof "")"#
  );
}

/// Tests that RETURNING is tokenized as KeywordReturning
#[test]
fn keyword_returning() {
  assert_token_stream!(
    SqliteDialect,
    "RETURNING",
    r#"(KeywordReturning "RETURNING")
(Eof "")"#
  );
}

/* DDL */

/// Tests that AUTOINCREMENT is tokenized as KeywordAutoIncrement
#[test]
fn keyword_autoincrement() {
  assert_token_stream!(
    SqliteDialect,
    "AUTOINCREMENT",
    r#"(KeywordAutoIncrement "AUTOINCREMENT")
(Eof "")"#
  );
}

/// Tests that ROWID is tokenized as KeywordRowid
#[test]
fn keyword_rowid() {
  assert_token_stream!(
    SqliteDialect,
    "ROWID",
    r#"(KeywordRowid "ROWID")
(Eof "")"#
  );
}

/// Tests that STRICT is tokenized as KeywordStrict
#[test]
fn keyword_strict() {
  assert_token_stream!(
    SqliteDialect,
    "STRICT",
    r#"(KeywordStrict "STRICT")
(Eof "")"#
  );
}

/// Tests that WITHOUT is tokenized as KeywordWithout
#[test]
fn keyword_without() {
  assert_token_stream!(
    SqliteDialect,
    "WITHOUT",
    r#"(KeywordWithout "WITHOUT")
(Eof "")"#
  );
}

/// Tests that VIRTUAL is tokenized as KeywordVirtual
#[test]
fn keyword_virtual() {
  assert_token_stream!(
    SqliteDialect,
    "VIRTUAL",
    r#"(KeywordVirtual "VIRTUAL")
(Eof "")"#
  );
}

/* commands */

/// Tests that PRAGMA is tokenized as KeywordPragma
#[test]
fn keyword_pragma() {
  assert_token_stream!(
    SqliteDialect,
    "PRAGMA",
    r#"(KeywordPragma "PRAGMA")
(Eof "")"#
  );
}

/// Tests that ATTACH is tokenized as KeywordAttach
#[test]
fn keyword_attach() {
  assert_token_stream!(
    SqliteDialect,
    "ATTACH",
    r#"(KeywordAttach "ATTACH")
(Eof "")"#
  );
}

/// Tests that DETACH is tokenized as KeywordDetach
#[test]
fn keyword_detach() {
  assert_token_stream!(
    SqliteDialect,
    "DETACH",
    r#"(KeywordDetach "DETACH")
(Eof "")"#
  );
}

/// Tests that VACUUM is tokenized as KeywordVacuum
#[test]
fn keyword_vacuum() {
  assert_token_stream!(
    SqliteDialect,
    "VACUUM",
    r#"(KeywordVacuum "VACUUM")
(Eof "")"#
  );
}

/* expressions */

/// Tests that GLOB is tokenized as KeywordGlob
#[test]
fn keyword_glob() {
  assert_token_stream!(
    SqliteDialect,
    "GLOB",
    r#"(KeywordGlob "GLOB")
(Eof "")"#
  );
}

/// Tests that ISNULL is tokenized as KeywordIsnull
#[test]
fn keyword_isnull() {
  assert_token_stream!(
    SqliteDialect,
    "ISNULL",
    r#"(KeywordIsnull "ISNULL")
(Eof "")"#
  );
}

/// Tests that NOTNULL is tokenized as KeywordNotnull
#[test]
fn keyword_notnull() {
  assert_token_stream!(
    SqliteDialect,
    "NOTNULL",
    r#"(KeywordNotnull "NOTNULL")
(Eof "")"#
  );
}

/// Tests that INDEXED BY is tokenized as a single KeywordIndexedBy token
#[test]
fn keyword_indexed_by() {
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
fn keyword_instead() {
  assert_token_stream!(
    SqliteDialect,
    "INSTEAD",
    r#"(KeywordInstead "INSTEAD")
(Eof "")"#
  );
}

/// Tests that NOTHING is tokenized as KeywordNothing
#[test]
fn keyword_nothing() {
  assert_token_stream!(
    SqliteDialect,
    "NOTHING",
    r#"(KeywordNothing "NOTHING")
(Eof "")"#
  );
}

/// Tests that CONFLICT is tokenized as KeywordConflict
#[test]
fn keyword_conflict() {
  assert_token_stream!(
    SqliteDialect,
    "CONFLICT",
    r#"(KeywordConflict "CONFLICT")
(Eof "")"#
  );
}

/// Tests that REPLACE is tokenized as KeywordReplace
#[test]
fn keyword_replace() {
  assert_token_stream!(
    SqliteDialect,
    "REPLACE",
    r#"(KeywordReplace "REPLACE")
(Eof "")"#
  );
}

/// Tests that IGNORE is tokenized as KeywordIgnore
#[test]
fn keyword_ignore() {
  assert_token_stream!(
    SqliteDialect,
    "IGNORE",
    r#"(KeywordIgnore "IGNORE")
(Eof "")"#
  );
}

/// Tests that ABORT is tokenized as a plain Identifier, not a keyword
#[test]
fn abort_is_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "ABORT",
    r#"(Identifier "ABORT")
(Eof "")"#
  );
}

/// Tests that FAIL is tokenized as a plain Identifier, not a keyword
#[test]
fn fail_is_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "FAIL",
    r#"(Identifier "FAIL")
(Eof "")"#
  );
}

/// Tests that EXCLUSIVE is tokenized as a plain Identifier, not a keyword
#[test]
fn exclusive_is_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "EXCLUSIVE",
    r#"(Identifier "EXCLUSIVE")
(Eof "")"#
  );
}

/* transaction */

/// Tests that RECURSIVE is tokenized as KeywordRecursive
#[test]
fn keyword_recursive() {
  assert_token_stream!(
    SqliteDialect,
    "RECURSIVE",
    r#"(KeywordRecursive "RECURSIVE")
(Eof "")"#
  );
}

/// Tests that SAVEPOINT is tokenized as KeywordSavepoint
#[test]
fn keyword_savepoint() {
  assert_token_stream!(
    SqliteDialect,
    "SAVEPOINT",
    r#"(KeywordSavepoint "SAVEPOINT")
(Eof "")"#
  );
}

/// Tests that RELEASE is tokenized as KeywordRelease
#[test]
fn keyword_release() {
  assert_token_stream!(
    SqliteDialect,
    "RELEASE",
    r#"(KeywordRelease "RELEASE")
(Eof "")"#
  );
}

/// Tests that DEFERRED is tokenized as KeywordDeferred
#[test]
fn keyword_deferred() {
  assert_token_stream!(
    SqliteDialect,
    "DEFERRED",
    r#"(KeywordDeferred "DEFERRED")
(Eof "")"#
  );
}

/// Tests that IMMEDIATE is tokenized as KeywordImmediate
#[test]
fn keyword_immediate() {
  assert_token_stream!(
    SqliteDialect,
    "IMMEDIATE",
    r#"(KeywordImmediate "IMMEDIATE")
(Eof "")"#
  );
}
