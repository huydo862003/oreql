use super::*;

#[test]
fn tsql__exists__subquery__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EXISTS (SELECT 1 FROM t)",
    r#"(ExistsExpression
  (KeywordExists "EXISTS")
  (SubqueryExpression
    (Whitespace " ")
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))))
    (RParen ")")))"#
  );
}
