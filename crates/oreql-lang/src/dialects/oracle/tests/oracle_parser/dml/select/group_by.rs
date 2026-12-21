use super::*;

#[test]
fn oracle__select__group_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a, count(*) FROM t GROUP BY a",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordA "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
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
    (KeywordA "a")))"#
  );
}
