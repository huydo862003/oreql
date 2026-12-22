use super::*;

/// SUM with ALL quantifier - ISO SQL E091-06 aggregate with set quantifier
#[test]
fn base__function_calls__sum_all__should_parse() {
  assert_expression!(
    "SUM(ALL x)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (SetQuantifier
    (KeywordAll "ALL"))
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// STDDEV_POP / STDDEV_SAMP - ISO SQL E091 aggregate functions
#[test]
fn base__function_calls__stddev__should_parse() {
  assert_expression!(
    "STDDEV_POP(x)",
    r#"(CallExpression
  (Identifier "STDDEV_POP")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
  assert_expression!(
    "STDDEV_SAMP(x)",
    r#"(CallExpression
  (Identifier "STDDEV_SAMP")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// VAR_POP / VAR_SAMP - ISO SQL E091 aggregate functions
#[test]
fn base__function_calls__var__should_parse() {
  assert_expression!(
    "VAR_POP(x)",
    r#"(CallExpression
  (Identifier "VAR_POP")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// REGR_* linear regression aggregate functions - ISO SQL T612
#[test]
fn base__function_calls__regr_slope__should_parse() {
  assert_expression!(
    "REGR_SLOPE(y, x)",
    r#"(CallExpression
  (Identifier "REGR_SLOPE")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// ARRAY_AGG - ISO SQL T040 array aggregate
#[test]
fn base__function_calls__array_agg__should_parse() {
  assert_expression!(
    "ARRAY_AGG(x)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// ARRAY_AGG with ORDER BY - ISO SQL T040
#[test]
fn base__function_calls__array_agg_order_by__should_parse() {
  assert_expression!(
    "ARRAY_AGG(x ORDER BY id)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (Identifier "x")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")))
  (RParen ")"))"#
  );
}

/// LISTAGG - ISO SQL T616 list aggregate
#[test]
fn base__function_calls__listagg__should_parse() {
  assert_expression!(
    "LISTAGG(name, ', ')",
    r#"(CallExpression
  (Identifier "LISTAGG")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "', '"))
  (RParen ")"))"#
  );
}

/// PERCENTILE_CONT - ISO SQL T612 ordered-set aggregate with WITHIN GROUP
#[test]
fn base__function_calls__percentile_cont__should_parse() {
  assert_expression!(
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

/// Aggregate function with FILTER (WHERE ...) clause
#[test]
fn base__function_calls__aggregate_with_filter__should_parse() {
  assert_expression!(
    "count(*) FILTER (WHERE active = true)",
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
    (Identifier "active")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (BooleanLiteral
      (Whitespace " ")
      (KeywordTrue "true")))
  (RParen ")"))"#
  );
}
