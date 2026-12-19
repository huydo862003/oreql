use super::*;

#[test]
fn mysql__select__values_row__should_parse() {
  assert_tree!(
    "VALUES ROW(1, 'a'), ROW(2, 'b')",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))
    (Comma ",")
    (RowExpression
      (Whitespace " ")
      (KeywordRow "ROW")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'b'"))
      (RParen ")"))))"#
  );
}
