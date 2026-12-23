use super::*;

#[test]
fn redshift__select__having__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT dept, COUNT(*) FROM t GROUP BY dept HAVING COUNT(*) > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "dept"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "COUNT")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
