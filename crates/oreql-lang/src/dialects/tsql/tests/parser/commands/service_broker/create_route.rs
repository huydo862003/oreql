use super::*;

#[test]
fn tsql__commands__create_route__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE ROUTE r1 WITH SERVICE_NAME = 's1', ADDRESS = 'LOCAL'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRoute "ROUTE")
  (Whitespace " ")
  (Identifier "r1")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "SERVICE_NAME")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'s1'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "ADDRESS")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'LOCAL'")))))"#
  );
}
