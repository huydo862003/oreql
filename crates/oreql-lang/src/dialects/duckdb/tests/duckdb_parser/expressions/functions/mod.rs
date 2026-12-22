use super::*;

#[test]
fn duckdb__expr__function__basic__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "count(*)",
    r#"(CallExpression
  (Identifier "count")
  (LParen "(")
  (StarExpression
    (Star "*"))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__with_args__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "concat(a, b, c)",
    r#"(CallExpression
  (Identifier "concat")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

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
fn duckdb__expr__function__case_when__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "CASE WHEN x > 0 THEN 'pos' ELSE 'neg' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'pos'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'neg'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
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
fn duckdb__expr__function__named_arg__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "func(x := 1)",
    r#"(CallExpression
  (Identifier "func")
  (LParen "(")
  (BinaryExpression
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (ColonEq ":="))
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__coalesce__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "COALESCE(a, b, c)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__nullif__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "NULLIF(a, 0)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__function__simple_case__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "CASE x WHEN 1 THEN 'a' WHEN 2 THEN 'b' ELSE 'c' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (Whitespace " ")
  (Identifier "x")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'a'")))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'b'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'c'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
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
