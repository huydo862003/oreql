use super::*;

#[test]
fn redshift__drop_database__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP DATABASE mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn redshift__drop_database__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
