use super::*;

#[test]
fn tsql__commands__create_login__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE LOGIN app_login WITH PASSWORD = 'secret'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordLogin "LOGIN")
  (Whitespace " ")
  (Identifier "app_login")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "PASSWORD")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'secret'")))))"#
  );
}

#[test]
fn tsql__commands__create_user_for_login__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE USER app_user FOR LOGIN app_login",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "app_user")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordLogin "LOGIN")
  (Whitespace " ")
  (Identifier "app_login"))"#
  );
}
