use super::*;

#[test]
fn tsql__commands__create_credential__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE CREDENTIAL my_cred WITH IDENTITY = 'domain\\user', SECRET = 'pass'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordCredential "CREDENTIAL")
  (Whitespace " ")
  (Identifier "my_cred")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'domain\\user'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "SECRET")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'pass'")))))"#
  );
}
