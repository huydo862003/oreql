use super::*;

#[test]
fn redshift__in_list__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "id IN (1, 2, 3)",
    r#"(InExpression
  (Identifier "id")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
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
  (RParen ")"))"#
  );
}

#[test]
fn redshift__not_in__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "id NOT IN (1, 2, 3)",
    r#"(InExpression
  (Identifier "id")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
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
  (RParen ")"))"#
  );
}

#[test]
fn redshift__in_subquery__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col IN (SELECT id FROM t)",
    r#"(InExpression
  (Identifier "col")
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
          (Identifier "id")))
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
fn redshift__not_in_subquery__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col NOT IN (SELECT id FROM t)",
    r#"(InExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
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
          (Identifier "id")))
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
fn redshift__any__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a = ANY (SELECT b FROM t)",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Eq "="))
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
            (Identifier "b")))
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
fn redshift__all__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a > ALL (SELECT b FROM t)",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (AllExpression
    (Whitespace " ")
    (KeywordAll "ALL")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (Whitespace " ")
            (Identifier "b")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t"))))
      (RParen ")"))))"#
  );
}
