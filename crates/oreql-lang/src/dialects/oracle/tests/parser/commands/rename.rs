use super::*;

/// Oracle `RENAME old_table TO new_table`: rename a table, view, or sequence
#[test]
fn oracle__rename__table__should_parse() {
  assert_tree!(
    OracleDialect,
    "RENAME old_table TO new_table",
    r#"(OracleRenameStatement
  (KeywordRename "RENAME")
  (Whitespace " ")
  (Identifier "old_table")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "new_table"))"#
  );
}

/// Oracle `PURGE TABLE t`: permanently delete a dropped table from the recycle bin
#[test]
fn oracle__purge__table__should_parse() {
  assert_tree!(
    OracleDialect,
    "PURGE TABLE t",
    r#"(PurgeStatement
  (KeywordPurge "PURGE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Oracle `PURGE RECYCLEBIN`: empty the current user's recycle bin
#[test]
fn oracle__purge__recyclebin__should_parse() {
  assert_tree!(
    OracleDialect,
    "PURGE RECYCLEBIN",
    r#"(PurgeStatement
  (KeywordPurge "PURGE")
  (Whitespace " ")
  (Identifier "RECYCLEBIN"))"#
  );
}
