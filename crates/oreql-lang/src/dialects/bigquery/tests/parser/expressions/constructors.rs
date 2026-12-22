use super::*;

/// BigQuery ARRAY[...] constructor
#[test]
fn bigquery__constructors__array_constructor__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "ARRAY[1, 2, 3]",
    r#"(ArrayExpression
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
  (RBracket "]"))"#
  );
}

/// BigQuery ARRAY(SELECT ...) subquery form
#[test]
fn bigquery__constructors__array_subquery__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "ARRAY(SELECT 1)",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (SubqueryExpression
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))))
    (RParen ")")))"#
  );
}

/// BigQuery STRUCT(...) constructor
#[test]
fn bigquery__constructors__struct__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "STRUCT(1, 'text')",
    r#"(StructExpression
  (KeywordStruct "STRUCT")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'text'"))
  (RParen ")"))"#
  );
}
