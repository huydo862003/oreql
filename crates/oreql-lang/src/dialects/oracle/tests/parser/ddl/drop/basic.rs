use super::*;

/// Oracle DROP INDEX IF EXISTS
#[test]
fn oracle__drop_index__if_exists__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP INDEX IF EXISTS idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}

/// Oracle DROP SEQUENCE
#[test]
fn oracle__drop_sequence__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP SEQUENCE seq",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq"))"#
  );
}

/// Oracle DROP INDEX (DropIndexStatement)
#[test]
fn oracle__drop_index__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP INDEX idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}

/// Oracle DROP SYNONYM
#[test]
fn oracle__drop_synonym__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP SYNONYM s",
    r#"(DropSynonymStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSynonym "SYNONYM")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

/// Oracle DROP VIEW
#[test]
fn oracle__drop_view__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v"))"#
  );
}

/// Oracle DROP VIEW CASCADE CONSTRAINTS
#[test]
fn oracle__drop_view__cascade_constraints__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP VIEW v CASCADE CONSTRAINTS",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE"))
  (Whitespace " ")
  (KeywordConstraints "CONSTRAINTS"))"#
  );
}

/// Oracle DROP DATABASE LINK
#[test]
fn oracle__drop_database_link__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP DATABASE LINK dbl",
    r#"(DropDatabaseLinkStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (KeywordLink "LINK")
  (Whitespace " ")
  (Identifier "dbl"))"#
  );
}
