use super::*;

/// IN expression with literal values
#[test]
fn postgres__in_list__in_expression__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// NOT IN expression with literal values
#[test]
fn postgres__in_list__not_in_expression__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// IN expression with subquery - SubqueryExpression includes parens and FromClause is under SelectStatement
#[test]
fn postgres__in_list__in_subquery__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x IN (SELECT val FROM t)",
    r#"(InExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (SubqueryExpression
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (ColumnReference
          (Whitespace " ")
          (Identifier "val")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (TableReference
            (Whitespace " ")
            (Identifier "t"))))))
  (RParen ")"))"#
  );
}
