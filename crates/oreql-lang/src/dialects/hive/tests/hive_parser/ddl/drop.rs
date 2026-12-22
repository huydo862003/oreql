use super::*;

#[test]
fn hive__drop_table__purge__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP TABLE IF EXISTS t PURGE",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (  (Identifier "t"
  (Whitespace " ")
  (KeywordPurge "PURGE"))"#
  );
}

#[test]
fn hive__drop_database__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP DATABASE IF EXISTS mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (  (Identifier "mydb")"#
  );
}

#[test]
fn hive__drop_table__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t")"#
  );
}

#[test]
fn hive__drop_table__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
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
  (  (Identifier "t")"#
  );
}

#[test]
fn hive__drop_view__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (  (Identifier "v")"#
  );
}

#[test]
fn hive__drop_database__cascade__should_parse() {
  assert_tree!(
    HiveDialect,
    "DROP DATABASE mydb CASCADE",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (  (Identifier "mydb"
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
