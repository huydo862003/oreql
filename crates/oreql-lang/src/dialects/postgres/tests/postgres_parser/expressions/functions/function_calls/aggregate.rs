use super::*;

#[test]
fn postgres__count_star__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COUNT(*)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (StarExpression
    (Star "*"))
  (RParen ")"))"#
  );
}

/// SUM aggregate function
#[test]
fn postgres__sum__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "SUM(a)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (Identifier "a")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__string_agg_ordered__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "STRING_AGG(name, ', ' ORDER BY name)",
    r#"(CallExpression
  (Identifier "STRING_AGG")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "', '"))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__count_distinct__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "COUNT(DISTINCT col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__json_agg__with_order__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_AGG(x ORDER BY id)",
    r#"(CallExpression
  (Identifier "JSON_AGG")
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

#[test]
fn postgres__array_agg__with_order__should_parse() {
  assert_expression!(
    PostgresDialect,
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

#[test]
fn postgres__json_object_agg__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_OBJECT_AGG(key, value)",
    r#"(CallExpression
  (Identifier "JSON_OBJECT_AGG")
  (LParen "(")
  (KeywordKey "key")
  (Comma ",")
  (Whitespace " ")
  (KeywordValue "value")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__array_agg__distinct__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY_AGG(DISTINCT x)",
    r#"(CallExpression
  (Identifier "ARRAY_AGG")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__stddev__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__variance__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__percentile_cont__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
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

#[test]
fn postgres__jsonb_agg__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSONB_AGG(x)",
    r#"(CallExpression
  (Identifier "JSONB_AGG")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__jsonb_object_agg__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSONB_OBJECT_AGG(key, value)",
    r#"(CallExpression
  (Identifier "JSONB_OBJECT_AGG")
  (LParen "(")
  (KeywordKey "key")
  (Comma ",")
  (Whitespace " ")
  (KeywordValue "value")
  (RParen ")"))"#
  );
}
