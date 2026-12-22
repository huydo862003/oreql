use super::*;

#[test]
fn postgres__drop_role__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP ROLE IF EXISTS admin",
    r#"(DropRoleStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "admin"))"#
  );
}

#[test]
fn postgres__drop_role__multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP ROLE IF EXISTS r1, r2",
    r#"(DropRoleStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "r1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "r2"))"#
  );
}
