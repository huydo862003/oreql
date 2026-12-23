use super::*;

/// GROUP_CONCAT with separator argument
#[test]
fn mysql__group_concat__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "GROUP_CONCAT(x, ',')",
    r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (RParen ")"))"#
  );
}

/* SUBSTR */

#[test]
fn mysql__count_distinct__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__filter_over__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "SUM(x) FILTER (WHERE x > 0) OVER ()",
    r#"(WindowCallExpression
  (FilterExpression
    (CallExpression
      (Identifier "SUM")
      (LParen "(")
      (Identifier "x")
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
    (RParen ")")))"#
  );
}

#[test]
fn mysql__stddev__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__variance__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__percentile_cont__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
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
