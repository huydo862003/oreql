use super::*;

/// ANY with array expression: array is wrapped in ParenExpression
#[test]
fn postgres__any_all__any_array__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x = ANY(ARRAY[1, 2, 3])",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (AnyExpression
    (Whitespace " ")
    (KeywordAny "ANY")
    (ParenExpression
      (LParen "(")
      (ArrayExpression
        (KeywordArray "ARRAY")
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "3"))
        (RBracket "]"))
      (RParen ")"))))"#
  );
}

/// ALL with subquery: subquery is wrapped in SubqueryExpression including parens
#[test]
fn postgres__any_all__all_subquery__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x > ALL(SELECT val FROM t)",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (AllExpression
    (Whitespace " ")
    (KeywordAll "ALL")
    (SubqueryExpression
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

/// ANY with subquery
#[test]
fn postgres__any_all__any_subquery__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x = ANY(SELECT val FROM t)",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (AnyExpression
    (Whitespace " ")
    (KeywordAny "ANY")
    (SubqueryExpression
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

#[test]
fn postgres__any__all__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a = ALL(ARRAY[1, 2, 3])",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (AllExpression
    (Whitespace " ")
    (KeywordAll "ALL")
    (ParenExpression
      (LParen "(")
      (ArrayExpression
        (KeywordArray "ARRAY")
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "3"))
        (RBracket "]"))
      (RParen ")"))))"#
  );
}
