use super::*;

#[test]
fn tsql__if_else_begin_end__should_parse() {
  assert_tree!(
    TsqlDialect,
    "IF @x > 0 BEGIN SELECT 1 END ELSE BEGIN SELECT 0 END",
    r#"(IfStatement
  (KeywordIf "IF")
  (BinaryExpression
    (PositionalParameter
      (Whitespace " ")
      (Parameter "@x"))
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (BeginStatement
    (Whitespace " ")
    (KeywordBegin "BEGIN")
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))))
    (Whitespace " ")
    (KeywordEnd "END"))
  (Whitespace " ")
  (KeywordElse "ELSE")
  (BeginStatement
    (Whitespace " ")
    (KeywordBegin "BEGIN")
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))))
    (Whitespace " ")
    (KeywordEnd "END")))"#
  );
}
