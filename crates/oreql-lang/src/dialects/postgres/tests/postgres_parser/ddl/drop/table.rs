use super::*;

/// DROP TABLE basic
#[test]
fn postgres__drop_table__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/// DROP TABLE IF EXISTS
#[test]
fn postgres__drop_table__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TABLE IF EXISTS t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

/// DROP TABLE IF EXISTS CASCADE
#[test]
fn postgres__drop_table__if_exists_cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TABLE IF EXISTS t CASCADE",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
