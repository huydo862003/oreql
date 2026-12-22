use super::*;

#[test]
fn hive__drop_database__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"DROP DATABASE mydb"#,
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn hive__drop_database__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"DROP DATABASE IF EXISTS mydb"#,
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn hive__drop_database__cascade__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"DROP DATABASE mydb CASCADE"#,
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
