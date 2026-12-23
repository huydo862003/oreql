use super::*;

use crate::types::OreqlDiagnosticKind;

/// Function call with arguments
#[test]
fn base__function_calls__function_call__should_parse() {
  assert_expression!(
    "coalesce(a, b, c)",
    r#"(CallExpression
  (Identifier "coalesce")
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

/// FILTER with WHERE (happy path)
#[test]
fn base__function_calls__filter_with_where__should_parse() {
  assert_expression!(
    "count(*) FILTER (WHERE x > 0)",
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
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")"))"#
  );
}

/// DISTINCT inside aggregate call
#[test]
fn base__function_calls__count_distinct__should_parse() {
  assert_expression!(
    "COUNT(DISTINCT x)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// ORDER BY inside aggregate call (e.g string_agg)
#[test]
fn base__function_calls__aggregate_with_order_by__should_parse() {
  assert_expression!(
    "string_agg(name, ',' ORDER BY name)",
    r#"(CallExpression
  (Identifier "string_agg")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")))
  (RParen ")"))"#
  );
}

/// FILTER without WHERE emits a diagnostic
#[test]
fn base__function_calls__filter_missing_where__should_parse() {
  assert_expression!(
    "count(*) FILTER (1 + 2)",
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
  (BinaryExpression
    (NumberLiteral
      (Number "1"))
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (NumberLiteral
      (Whitespace " ")
      (Number "2")))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::ExpectedToken { expected: "WHERE" }]
  );
}

/// MATCH without AGAINST emits a diagnostic
#[test]
fn base__function_calls__match_missing_against__should_parse() {
  assert_expression!(
    "MATCH(a)",
    r#"(MatchAgainstExpression
  (KeywordMatch "MATCH")
  (LParen "(")
  (Identifier "a")
  (RParen ")"))"#,
    vec![
      OreqlDiagnosticKind::ExpectedToken {
        expected: "AGAINST"
      },
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
      OreqlDiagnosticKind::ExpectedExpression,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    ]
  );
}

#[test]
fn base__function_calls__format_json__should_parse() {
  assert_expression!(
    "col FORMAT JSON",
    r#"(FormatExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordJson "JSON"))"#
  );
}

/// NULLIF standard two-arg function
#[test]
fn base__function_calls__nullif__should_parse() {
  assert_expression!(
    "NULLIF(a, b)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/// GREATEST - SQL:2023 variadic comparison function
#[test]
fn base__function_calls__greatest__should_parse() {
  assert_expression!(
    "GREATEST(a, b, c)",
    r#"(CallExpression
  (Identifier "GREATEST")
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

/// LEAST - SQL:2023 variadic comparison function
#[test]
fn base__function_calls__least__should_parse() {
  assert_expression!(
    "LEAST(a, b, c)",
    r#"(CallExpression
  (Identifier "LEAST")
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

/// ANY_VALUE - SQL:2023 aggregate function
#[test]
fn base__function_calls__any_value__should_parse() {
  assert_expression!(
    "ANY_VALUE(col)",
    r#"(CallExpression
  (Identifier "ANY_VALUE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// COALESCE - ISO SQL F261-04 (returns first non-null argument)
#[test]
fn base__function_calls__coalesce__should_parse() {
  assert_expression!(
    "COALESCE(a, b, 0)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// Scalar subquery as value expression - ISO SQL F471
#[test]
fn base__function_calls__scalar_subquery__should_parse() {
  assert_expression!(
    "(SELECT MAX(price) FROM products)",
    r#"(SubqueryExpression
  (LParen "(")
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (CallExpression
          (Whitespace " ")
          (Identifier "MAX")
          (LParen "(")
          (Identifier "price")
          (RParen ")"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "products"))))
  (RParen ")"))"#
  );
}
