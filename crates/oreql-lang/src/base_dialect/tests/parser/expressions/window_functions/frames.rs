use super::*;

/// Window function with frame clause
#[test]
fn base__window_functions__window_function_with_frame__should_parse() {
  assert_expression!(
    "sum(x) OVER (ORDER BY y ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "sum")
    (LParen "(")
    (Identifier "x")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "y")))
    (WindowFrame
      (Whitespace " ")
      (KeywordRows "ROWS")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordUnbounded "UNBOUNDED")
        (Whitespace " ")
        (KeywordPreceding "PRECEDING"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordCurrentRow "CURRENT ROW")))
    (RParen ")")))"#
  );
}

/// Window function with EXCLUDE CURRENT ROW
#[test]
fn base__window_functions__window_function_with_exclude__should_parse() {
  assert_expression!(
    "ROW_NUMBER() OVER (ORDER BY a ROWS UNBOUNDED PRECEDING EXCLUDE CURRENT ROW)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "ROW_NUMBER")
    (LParen "(")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "a")))
    (WindowFrame
      (Whitespace " ")
      (KeywordRows "ROWS")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordUnbounded "UNBOUNDED")
        (Whitespace " ")
        (KeywordPreceding "PRECEDING"))
      (Whitespace " ")
      (KeywordExclude "EXCLUDE")
      (WindowExclude
        (Whitespace " ")
        (KeywordCurrentRow "CURRENT ROW")))
    (RParen ")")))"#
  );
}

/// Window function with GROUPS frame unit
#[test]
fn base__window_functions__window_function_with_groups_frame__should_parse() {
  assert_expression!(
    "sum(x) OVER (ORDER BY y GROUPS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "sum")
    (LParen "(")
    (Identifier "x")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "y")))
    (WindowFrame
      (Whitespace " ")
      (KeywordGroups "GROUPS")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordUnbounded "UNBOUNDED")
        (Whitespace " ")
        (KeywordPreceding "PRECEDING"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordCurrentRow "CURRENT ROW")))
    (RParen ")")))"#
  );
}

/// Window function with RANGE frame unit (time-based or value-based ranges)
#[test]
fn base__window_functions__window_function_with_range_frame__should_parse() {
  assert_expression!(
    "sum(x) OVER (ORDER BY y RANGE BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "sum")
    (LParen "(")
    (Identifier "x")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "y")))
    (WindowFrame
      (Whitespace " ")
      (KeywordRange "RANGE")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordUnbounded "UNBOUNDED")
        (Whitespace " ")
        (KeywordPreceding "PRECEDING"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (WindowFrameBound
        (Whitespace " ")
        (KeywordCurrentRow "CURRENT ROW")))
    (RParen ")")))"#
  );
}
