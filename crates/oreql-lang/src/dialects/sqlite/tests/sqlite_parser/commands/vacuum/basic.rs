use super::*;

/// VACUUM without target rebuilds the main database file
#[test]
fn sqlite__vacuum_statement__without_target__should_parse() {
  assert_tree!(
    SqliteDialect,
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}

/// VACUUM with a schema name targets a specific attached database
#[test]
fn sqlite__vacuum_statement__with_named_schema__should_parse() {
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

/// VACUUM INTO copies the vacuumed database to a file path
#[test]
fn sqlite__vacuum_statement__with_into_clause__should_parse() {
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
