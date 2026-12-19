use super::*;

#[test]
fn tsql__update__top__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE TOP (10) t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TopClause
    (Whitespace " ")
    (KeywordTop "TOP")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "10"))
      (RParen ")")))
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
