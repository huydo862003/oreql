use super::*;

/// WITHIN GROUP ordered set aggregate
#[test]
fn base__window_functions__within_group__should_parse() {
  assert_expression!(
    "percentile_cont(0.5) WITHIN GROUP (ORDER BY salary)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "percentile_cont")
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
fn base__ordered_set__percentile_other__should_parse() {
  assert_expression!(
    "PERCENTILE_DISC(0.9) WITHIN GROUP (ORDER BY score)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "PERCENTILE_DISC")
    (LParen "(")
    (NumberLiteral
      (Number "0.9"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "score")))
  (RParen ")"))"#
  );
}

#[test]
fn base__ordered_set__mode__should_parse() {
  assert_expression!(
    "MODE() WITHIN GROUP (ORDER BY value)",
    r#"(WithinGroupExpression
  (CallExpression
    (KeywordMode "MODE")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (KeywordValue "value")))
  (RParen ")"))"#
  );
}
