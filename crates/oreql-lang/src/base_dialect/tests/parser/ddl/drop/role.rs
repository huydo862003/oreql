use super::*;

#[test]
fn base__drop_role__basic__should_parse() {
  assert_tree!(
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
fn base__drop_role__if_exists__should_parse() {
  assert_tree!(
    "DROP ROLE IF EXISTS readonly",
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
  (Identifier "readonly"))"#
  );
}
