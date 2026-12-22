use super::*;

#[test]
fn sqlite__expression__is_distinct_from__should_parse() {
  assert_expression!(
    SqliteDialect,
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn sqlite__expression__is_not_expr__should_parse() {
  assert_expression!(
    SqliteDialect,
    "a IS NOT b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn sqlite__expression__row_value_in_values__should_parse() {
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
