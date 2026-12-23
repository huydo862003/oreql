use super::*;

#[test]
fn duckdb__expr__predicate__in_list__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IN (1, 2, 3)",
    r#"(InExpression
  (Identifier "x")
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
fn duckdb__expr__predicate__not_in__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x NOT IN (1, 2, 3)",
    r#"(InExpression
  (Identifier "x")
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
fn duckdb__expr__predicate__any_subquery__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x > ANY (SELECT v FROM t)",
    r#"(BinaryExpression
  (Identifier "x")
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
            (Identifier "v")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t"))))
      (RParen ")"))))"#
  );
}
