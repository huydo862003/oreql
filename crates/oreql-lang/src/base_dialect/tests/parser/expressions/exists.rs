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

#[test]
fn base__exists__other__should_parse() {
  assert_expression!(
    "EXISTS (SELECT 1 FROM orders WHERE user_id = u.id AND status = 'active')",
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
          (Identifier "orders")))
      (WhereClause
        (Whitespace " ")
        (KeywordWhere "WHERE")
        (BinaryExpression
          (BinaryExpression
            (Whitespace " ")
            (Identifier "user_id")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (DotExpression
              (Whitespace " ")
              (Identifier "u")
              (Dot ".")
              (Identifier "id")))
          (Operator
            (Whitespace " ")
            (KeywordAnd "AND"))
          (BinaryExpression
            (Whitespace " ")
            (Identifier "status")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (StringLiteral
              (Whitespace " ")
              (String "'active'"))))))
    (RParen ")")))"#
  );
}
