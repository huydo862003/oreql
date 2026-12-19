use super::*;

#[test]
fn tsql__select__grouping_sets__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT a, b, COUNT(*) FROM t GROUP BY GROUPING SETS ((a, b), (a), ())",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b"))
    (Comma ",")
    (CallExpression
      (Whitespace " ")
      (Identifier "COUNT")
      (LParen "(")
      (StarExpression
        (Star "*"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (GroupingSets
      (Whitespace " ")
      (KeywordGroupingSets "GROUPING SETS")
      (Whitespace " ")
      (LParen "(")
      (TupleExpression
        (LParen "(")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (Identifier "a")
        (RParen ")"))
      (Comma ",")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (RParen ")"))
      (RParen ")"))))"#
  );
}
