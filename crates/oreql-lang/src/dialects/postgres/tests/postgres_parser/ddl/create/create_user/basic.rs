use super::*;

#[test]
fn postgres__create_user__with_password__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE USER alice WITH PASSWORD 'secret'",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'secret'"))"#
  );
}
