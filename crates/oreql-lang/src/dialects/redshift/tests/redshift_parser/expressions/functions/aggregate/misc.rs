use super::*;

#[test]
fn redshift__array_agg__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ARRAY_AGG(col ORDER BY col ASC)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (Identifier "col")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordAsc "ASC"))))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__string_agg__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "STRING_AGG(col, ',' ORDER BY col)",
    r#"(CallExpression
  (Identifier "STRING_AGG")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "col")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__bit_and__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "BIT_AND(col)",
    r#"(CallExpression
  (Identifier "BIT_AND")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__bit_or__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "BIT_OR(col)",
    r#"(CallExpression
  (Identifier "BIT_OR")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__bool_and__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "BOOL_AND(col)",
    r#"(CallExpression
  (Identifier "BOOL_AND")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__bool_or__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "BOOL_OR(col)",
    r#"(CallExpression
  (Identifier "BOOL_OR")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__hll__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "HLL(col)",
    r#"(CallExpression
  (Identifier "HLL")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__hll_cardinality__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "HLL_CARDINALITY(col)",
    r#"(CallExpression
  (Identifier "HLL_CARDINALITY")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__hll_combine__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "HLL_COMBINE(col)",
    r#"(CallExpression
  (Identifier "HLL_COMBINE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__hll_create_sketch__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "HLL_CREATE_SKETCH(col)",
    r#"(CallExpression
  (Identifier "HLL_CREATE_SKETCH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__aggregate_over_empty_window__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SUM(a) OVER ()",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "SUM")
    (LParen "(")
    (Identifier "a")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__array_agg_order_by__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ARRAY_AGG(a ORDER BY b)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (Identifier "a")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "b")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__grouping__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "GROUPING(a, b)",
    r#"(CallExpression
  (Identifier "GROUPING")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
