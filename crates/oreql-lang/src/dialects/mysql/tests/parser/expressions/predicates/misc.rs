use super::*;

/// MySQL expr operator ANY/SOME/ALL (subquery) quantified comparison
#[test]
fn mysql__expr__any_subquery__should_parse() {
  assert_expression!(
    MysqlDialect,
    "col > ANY (SELECT val FROM t)",
    r#"(BinaryExpression
  (Identifier "col")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (AnyExpression
    (Whitespace " ")
    (KeywordAny "ANY")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (Whitespace " ")
            (Identifier "val")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t"))))
      (RParen ")"))))"#
  );
}
