use super::*;

#[test]
fn postgres__select__values_query__should_parse() {
  assert_tree!(
    "VALUES (1, 'a'), (2, 'b')",
    r#"(SelectStatement
  (ValuesClause
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'a'"))
      (RParen ")"))
    (Comma ",")
    (TupleExpression
      (Whitespace " ")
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
