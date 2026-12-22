use super::*;

/// CREATE EXTENSION IF NOT EXISTS with a quoted name containing hyphen
#[test]
fn postgres__create_extension__quoted_name__should_parse() {
  assert_tree!(
    PostgresDialect,
    r#"CREATE EXTENSION IF NOT EXISTS "uuid-ossp""#,
    r#"(CreateExtensionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExtension "EXTENSION")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "\"uuid-ossp\""))"#
  );
}

/// DROP EXTENSION
#[test]
fn postgres__drop_extension__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP EXTENSION uuid_ossp",
    r#"(DropExtensionStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordExtension "EXTENSION")
  (Whitespace " ")
  (Identifier "uuid_ossp"))"#
  );
}

/// CREATE SEQUENCE seq START 1 INCREMENT BY 1 - Postgres allows START without WITH
#[test]
fn postgres__create_sequence__start_without_with__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SEQUENCE seq START 1 INCREMENT BY 1",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (Whitespace " ")
  (KeywordStart "START")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

/// ALTER SEQUENCE RESTART WITH
#[test]
fn postgres__alter_sequence__restart_with__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE seq RESTART WITH 1",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (AlterSequenceRestartClause
    (Whitespace " ")
    (KeywordRestart "RESTART")
    (Whitespace " ")
    (KeywordWith "WITH")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// LOCK TABLE ... IN EXCLUSIVE MODE (single table)
#[test]
fn postgres__lock_table__in_exclusive_mode__should_parse() {
  assert_tree!(
    PostgresDialect,
    "LOCK TABLE t IN EXCLUSIVE MODE",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (LockModeClause
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordExclusive "EXCLUSIVE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}
