use super::*;

#[test]
fn sqlite__select__keyword_abort_as_column__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT abort, fail, exclusive FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordAbort "abort")
      (Comma ",")
      (Whitespace " ")
      (KeywordFail "fail")
      (Comma ",")
      (Whitespace " ")
      (KeywordExclusive "exclusive")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn sqlite__select__keyword_query_plan_as_table_names__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM query, plan",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (KeywordQuery "query"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (KeywordPlan "plan"))))"#
  );
}
