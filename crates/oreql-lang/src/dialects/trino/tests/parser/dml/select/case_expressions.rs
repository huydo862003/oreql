use super::*;

/// Trino CASE expr WHEN predicate fragment: `> 100` parsed as unary expression
#[test]
fn trino__case__predicate_fragment__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT CASE x WHEN > 100 THEN 'big' ELSE 'small' END FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CaseExpression
        (Whitespace " ")
        (KeywordCase "CASE")
        (Whitespace " ")
        (Identifier "x")
        (WhenClause
          (Whitespace " ")
          (KeywordWhen "WHEN")
          (BinaryExpression
            (Operator
              (Whitespace " ")
              (Gt ">"))
            (NumberLiteral
              (Whitespace " ")
              (Number "100")))
          (Whitespace " ")
          (KeywordThen "THEN")
          (StringLiteral
            (Whitespace " ")
            (String "'big'")))
        (ElseClause
          (Whitespace " ")
          (KeywordElse "ELSE")
          (StringLiteral
            (Whitespace " ")
            (String "'small'")))
        (Whitespace " ")
        (KeywordEnd "END"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
