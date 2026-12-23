use super::*;

/// NOT EXISTS expression (SQL standard mandatory)
#[test]
fn base__exists__not_exists__should_parse() {
  assert_expression!(
    "NOT EXISTS (SELECT 1 FROM t)",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (ExistsExpression
    (Whitespace " ")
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
      (RParen ")"))))"#
  );
}

/// EXISTS expression
#[test]
fn base__exists__exists_expression__should_parse() {
  assert_expression!(
    "EXISTS (1)",
    r#"(ExistsExpression
  (KeywordExists "EXISTS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (NumberLiteral
      (Number "1"))
    (RParen ")")))"#
  );
}
