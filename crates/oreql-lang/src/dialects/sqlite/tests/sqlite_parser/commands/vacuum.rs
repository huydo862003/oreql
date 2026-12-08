use super::*;

/// VACUUM rebuilds the database file
#[test]
fn vacuum() {
  assert_tree!(
    SqliteDialect,
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}

/// VACUUM INTO creates a vacuumed copy at a file path
#[test]
fn vacuum_into() {
  assert_tree!(
    SqliteDialect,
    "VACUUM INTO 'backup.db'",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (TableReference)
  (Whitespace " ")
  (KeywordInto "INTO")
  (StringLiteral
    (Whitespace " ")
    (String "'backup.db'")))"#
  );
}

/* named schema */

/// VACUUM with a named schema
#[test]
fn vacuum_named_schema() {
  assert_tree!(
    SqliteDialect,
    "VACUUM main",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (TableReference
    (Whitespace " ")
    (Identifier "main")))"#
  );
}
