use super::*;

#[test]
fn tsql__commands__create_endpoint__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE ENDPOINT ep_mirror STATE = STARTED AS TCP (LISTENER_PORT = 5022) FOR DATABASE_MIRRORING (ROLE = PARTNER)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordEndpoint "ENDPOINT")
  (Whitespace " ")
  (Identifier "ep_mirror")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "STATE")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (Whitespace " ")
    (Identifier "STARTED"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "TCP")
  (Whitespace " ")
  (LParen "(")
  (BinaryExpression
    (Identifier "LISTENER_PORT")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (NumberLiteral
      (Whitespace " ")
      (Number "5022")))
  (RParen ")")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "DATABASE_MIRRORING")
  (Whitespace " ")
  (LParen "(")
  (BinaryExpression
    (KeywordRole "ROLE")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (Whitespace " ")
    (Identifier "PARTNER"))
  (RParen ")"))"#
  );
}
