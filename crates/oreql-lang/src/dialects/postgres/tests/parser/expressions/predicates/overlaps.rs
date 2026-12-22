use super::*;

#[test]
fn postgres__expr__overlaps__should_parse() {
  assert_expression!(
    "(DATE '2020-01-01', DATE '2020-01-10') OVERLAPS (DATE '2020-01-05', DATE '2020-01-15')",
    r#"(OverlapsExpression
  (TupleExpression
    (LParen "(")
    (DateLiteral
      (KeywordDate "DATE")
      (StringLiteral
        (Whitespace " ")
        (String "'2020-01-01'")))
    (Comma ",")
    (DateLiteral
      (Whitespace " ")
      (KeywordDate "DATE")
      (StringLiteral
        (Whitespace " ")
        (String "'2020-01-10'")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOverlaps "OVERLAPS")
  (TupleExpression
    (Whitespace " ")
    (LParen "(")
    (DateLiteral
      (KeywordDate "DATE")
      (StringLiteral
        (Whitespace " ")
        (String "'2020-01-05'")))
    (Comma ",")
    (DateLiteral
      (Whitespace " ")
      (KeywordDate "DATE")
      (StringLiteral
        (Whitespace " ")
        (String "'2020-01-15'")))
    (RParen ")")))"#
  );
}

#[test]
fn postgres__overlaps__timestamp__should_parse() {
  assert_expression!(
    PostgresDialect,
    "(TIMESTAMP '2000-01-01', INTERVAL '1 day') OVERLAPS (TIMESTAMP '2000-01-01', TIMESTAMP '2001-01-01')",
    r#"(OverlapsExpression
  (TupleExpression
    (LParen "(")
    (TimestampLiteral
      (KeywordTimestamp "TIMESTAMP")
      (StringLiteral
        (Whitespace " ")
        (String "'2000-01-01'")))
    (Comma ",")
    (IntervalLiteral
      (Whitespace " ")
      (KeywordInterval "INTERVAL")
      (StringLiteral
        (Whitespace " ")
        (String "'1 day'")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOverlaps "OVERLAPS")
  (TupleExpression
    (Whitespace " ")
    (LParen "(")
    (TimestampLiteral
      (KeywordTimestamp "TIMESTAMP")
      (StringLiteral
        (Whitespace " ")
        (String "'2000-01-01'")))
    (Comma ",")
    (TimestampLiteral
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP")
      (StringLiteral
        (Whitespace " ")
        (String "'2001-01-01'")))
    (RParen ")")))"#
  );
}
