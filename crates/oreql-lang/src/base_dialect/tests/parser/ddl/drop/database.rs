use super::*;

#[test]
fn base__drop_database__with_if_exists__should_parse() {
  assert_tree!(
    "DROP DATABASE IF EXISTS db",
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
  (Identifier "db"))"#
  );
}

#[test]
fn base__drop_database__other__should_parse() {
  assert_tree!(
    "DROP DATABASE production",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "production"))"#
  );
}
