use super::*;

#[test]
fn redshift__count_star__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
fn redshift__count_distinct__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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
fn redshift__sum__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SUM(amount)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (Identifier "amount")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__min__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "MIN(price)",
    r#"(CallExpression
  (Identifier "MIN")
  (LParen "(")
  (Identifier "price")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__max__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "MAX(price)",
    r#"(CallExpression
  (Identifier "MAX")
  (LParen "(")
  (Identifier "price")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__avg__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "AVG(salary)",
    r#"(CallExpression
  (Identifier "AVG")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__approx_count_distinct__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "APPROX_COUNT_DISTINCT(col)",
    r#"(CallExpression
  (Identifier "APPROX_COUNT_DISTINCT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__count_all__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "COUNT(*) FILTER (WHERE a > 0)",
    r#"(FilterExpression
  (CallExpression
    (Identifier "COUNT")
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
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__count_filter__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "COUNT(*) FILTER (WHERE active = true)",
    r#"(FilterExpression
  (CallExpression
    (Identifier "COUNT")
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

#[test]
fn redshift__sum_distinct__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SUM(DISTINCT col)",
    r#"(CallExpression
  (Identifier "SUM")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__avg_distinct__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "AVG(DISTINCT col)",
    r#"(CallExpression
  (Identifier "AVG")
  (LParen "(")
  (SetQuantifier
    (KeywordDistinct "DISTINCT"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_avgx__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_AVGX(y, x)",
    r#"(CallExpression
  (Identifier "REGR_AVGX")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_avgy__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_AVGY(y, x)",
    r#"(CallExpression
  (Identifier "REGR_AVGY")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__count_all_distinct__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "COUNT(ALL col)",
    r#"(CallExpression
  (Identifier "COUNT")
  (LParen "(")
  (SetQuantifier
    (KeywordAll "ALL"))
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}
