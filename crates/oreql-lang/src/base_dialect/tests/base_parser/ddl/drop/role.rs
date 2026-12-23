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
