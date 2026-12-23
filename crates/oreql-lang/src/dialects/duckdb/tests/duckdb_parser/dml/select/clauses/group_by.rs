use super::*;

#[test]
fn duckdb__select__group_by__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT dept, count(*) FROM t GROUP BY dept",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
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
    (Identifier "dept")))"#
  );
}

#[test]
fn duckdb__select__group_by_all__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT dept, count(*) FROM t GROUP BY ALL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")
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
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))))"#
  );
}
