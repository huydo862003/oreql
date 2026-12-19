use super::*;

#[test]
fn tsql__commands__create_application_role__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE APPLICATION ROLE app_role1 WITH PASSWORD = 'StrongPassword!'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordApplication "APPLICATION")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "app_role1")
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
        (String "'StrongPassword!'")))))"#
  );
}
