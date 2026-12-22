use super::*;

#[test]
fn sqlite__row_value_in_values__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "(a, b) IN (VALUES (1, 2), (3, 4))",
    r#"(InExpression
  (TupleExpression
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")"))
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (SubqueryExpression
    (SelectStatement
      (ValuesClause
        (KeywordValues "VALUES")
        (TupleExpression
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "1"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "2"))
          (RParen ")"))
        (Comma ",")
        (TupleExpression
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "3"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "4"))
          (RParen ")")))))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__row_value_in_subquery__should_parse() {
  assert_expression!(
    SqliteDialect,
    "(a, b) IN (SELECT x, y FROM t)",
    r#"(InExpression
  (TupleExpression
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")"))
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (SubqueryExpression
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "x")
          (Comma ",")
          (Whitespace " ")
          (Identifier "y")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t")))))
  (RParen ")"))"#
  );
}

#[test]
fn sqlite__row_value_not_in__should_parse() {
  assert_expression!(
    SqliteDialect,
    "(a, b) NOT IN (VALUES (1, 2))",
    r#"(InExpression
  (TupleExpression
    (LParen "(")
    (Identifier "a")
    (Comma ",")
    (Whitespace " ")
    (Identifier "b")
    (RParen ")"))
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (SubqueryExpression
    (SelectStatement
      (ValuesClause
        (KeywordValues "VALUES")
        (TupleExpression
          (Whitespace " ")
          (LParen "(")
          (NumberLiteral
            (Number "1"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "2"))
          (RParen ")")))))
  (RParen ")"))"#
  );
}
