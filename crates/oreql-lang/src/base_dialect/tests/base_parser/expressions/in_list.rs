use super::*;

#[test]
fn base__in_list__not_in_expression__should_parse() {
  assert_expression!(
    "x NOT IN (1, 2)",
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
  (RParen ")"))"#
  );
}

/// IN expression with value list
#[test]
fn base__in_list__in_expression__should_parse() {
  assert_expression!(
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

/// IN expression with subquery wraps in SubqueryExpression
#[test]
fn base__in_list__in_expression_subquery__should_parse() {
  assert_expression!(
    "x IN (SELECT 1)",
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
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))))
  (RParen ")"))"#
  );
}
