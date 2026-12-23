use super::*;

#[test]
fn duckdb__expr__function__aggregate_filter__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "count(*) FILTER (WHERE active)",
    r#"(FilterExpression
  (CallExpression
    (Identifier "count")
    (LParen "(")
    (StarExpression
      (Star "*"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordFilter "FILTER")
  (Whitespace " ")
  (LParen "(")
  (KeywordWhere "WHERE")
  (Whitespace " ")
  (Identifier "active")
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__aggregate_order_by__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "string_agg(x, ',' ORDER BY x)",
    r#"(CallExpression
  (Identifier "string_agg")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "x")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__filter_over__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "count(*) FILTER (WHERE x > 0) OVER (PARTITION BY y)",
    r#"(WindowCallExpression
  (FilterExpression
    (CallExpression
      (Identifier "count")
      (LParen "(")
      (StarExpression
        (Star "*"))
      (RParen ")"))
    (Whitespace " ")
    (KeywordFilter "FILTER")
    (Whitespace " ")
    (LParen "(")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "y"))
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__expr__within_group__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY salary)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "PERCENTILE_CONT")
    (LParen "(")
    (NumberLiteral
      (Number "0.5"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "salary")))
  (RParen ")"))"#
  );
}
