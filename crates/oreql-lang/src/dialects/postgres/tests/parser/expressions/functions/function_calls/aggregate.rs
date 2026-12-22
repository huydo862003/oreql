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

/// PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY col) discrete percentile aggregate
#[test]
fn postgres__percentile_disc__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY salary)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "PERCENTILE_DISC")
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
