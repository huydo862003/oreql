use super::*;

#[test]
fn oracle__coalesce__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "coalesce(a, b, c)",
    r#"(CallExpression
  (Identifier "coalesce")
  (LParen "(")
  (KeywordA "a")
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
fn oracle__stddev__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__variance__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn oracle__percentile_cont__basic__should_parse() {
  assert_expression!(
    OracleDialect,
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
