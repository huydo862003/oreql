use super::*;

#[test]
fn redshift__create_role__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE ROLE admin",
    r#"(CreateRoleStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin"))"#
  );
}
