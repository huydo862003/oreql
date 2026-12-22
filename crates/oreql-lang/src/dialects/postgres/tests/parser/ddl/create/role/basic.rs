use super::*;

#[test]
fn postgres__create_role__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__create_role__with_options__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE ROLE admin WITH LOGIN SUPERUSER",
    r#"(CreateRoleStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "LOGIN")
  (Whitespace " ")
  (Identifier "SUPERUSER"))"#
  );
}

#[test]
fn postgres__create_role__with_replication__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE ROLE repl_user WITH REPLICATION",
    r#"(CreateRoleStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "repl_user")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordReplication "REPLICATION"))"#
  );
}
