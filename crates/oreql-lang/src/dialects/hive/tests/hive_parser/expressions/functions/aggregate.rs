use super::*;

#[test]
fn hive__count_distinct__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__explode__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "EXPLODE(arr)",
    r#"(CallExpression
  (Identifier "EXPLODE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

#[test]
fn hive__size__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "SIZE(arr)",
    r#"(CallExpression
  (Identifier "SIZE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

#[test]
fn hive__percentile__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "PERCENTILE(score, 0.9)",
    r#"(CallExpression
  (Identifier "PERCENTILE")
  (LParen "(")
  (Identifier "score")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0.9"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__collect_list__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "COLLECT_LIST(col)",
    r#"(CallExpression
  (Identifier "COLLECT_LIST")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn hive__collect_set__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "COLLECT_SET(col)",
    r#"(CallExpression
  (Identifier "COLLECT_SET")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn hive__stddev__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn hive__variance__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn hive__percentile_cont__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
