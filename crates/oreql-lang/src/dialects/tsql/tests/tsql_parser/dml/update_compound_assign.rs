use super::*;

#[test]
fn tsql__update__compound_assignment_operators__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE dbo.t SET cnt += 1, total -= 5 WHERE id = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (Identifier "t")))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (BinaryExpression
        (Whitespace " ")
        (Identifier "cnt")
        (Operator
          (Whitespace " ")
          (Plus "+")))
      (Operator
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Comma ",")
    (BinaryExpression
      (BinaryExpression
        (Whitespace " ")
        (Identifier "total")
        (Operator
          (Whitespace " ")
          (Minus "-")))
      (Operator
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "5"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
