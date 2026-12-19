use super::*;

#[test]
fn tsql__select__top_percent_with_ties__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT TOP 10 PERCENT WITH TIES a FROM t ORDER BY a",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "10"))
      (Whitespace " ")
      (KeywordPercent "PERCENT")
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (KeywordTies "TIES"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "a"))))"#
  );
}
