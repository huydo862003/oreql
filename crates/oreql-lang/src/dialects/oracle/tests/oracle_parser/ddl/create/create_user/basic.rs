use super::*;

#[test]
fn oracle__create_user__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE USER alice IDENTIFIED BY password123",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (AlterUserIdentifiedByClause
    (Whitespace " ")
    (KeywordIdentified "IDENTIFIED")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (Identifier "password123")))"#
  );
}

#[test]
fn oracle__create_role__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE ROLE admin_role",
    r#"(CreateRoleStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin_role"))"#
  );
}
