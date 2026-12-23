use super::*;

#[test]
fn redshift__drop_role__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP ROLE admin",
    r#"(DropRoleStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin"))"#
  );
}

#[test]
fn redshift__drop_role__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
