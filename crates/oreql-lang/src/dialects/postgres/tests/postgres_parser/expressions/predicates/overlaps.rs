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
