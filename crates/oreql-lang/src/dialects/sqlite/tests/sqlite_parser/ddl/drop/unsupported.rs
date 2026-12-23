use super::*;

/* DROP SCHEMA */

/// DROP SCHEMA parses as DropSchemaStatement in SQLite (inherited from base dialect)
#[test]
fn sqlite__drop_schema__unsupported__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP SCHEMA s",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

/* DROP SEQUENCE */

/// DROP SEQUENCE parses as DropSequenceStatement in SQLite (inherited from base dialect)
#[test]
fn sqlite__drop_sequence__unsupported__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP SEQUENCE s",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

/* DROP TYPE */

/// DROP TYPE parses as DropTypeStatement in SQLite (inherited from base dialect)
#[test]
fn sqlite__drop_type__unsupported__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP TYPE t",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/* DROP FUNCTION */

/// DROP FUNCTION parses as DropFunctionStatement in SQLite (inherited from base dialect)
#[test]
fn sqlite__drop_function__unsupported__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP FUNCTION f",
    r#"(DropFunctionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f"))"#
  );
}

/* DROP DATABASE */

/// DROP DATABASE parses as DropDatabaseStatement in SQLite (inherited from base dialect)
#[test]
fn sqlite__drop_database__unsupported__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DROP DATABASE db",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "db"))"#
  );
}
