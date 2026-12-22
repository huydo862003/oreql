use super::*;

#[test]
fn base__create_role__basic__should_parse() {
  assert_tree!(
    "CREATE ROLE admin",
    r#"(CreateRoleStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin"))"#
  );
}

#[test]
fn base__create_role__with_options__should_parse() {
  assert_tree!(
    "CREATE ROLE readonly NOLOGIN",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "NOLOGIN"))"#
  );
}
