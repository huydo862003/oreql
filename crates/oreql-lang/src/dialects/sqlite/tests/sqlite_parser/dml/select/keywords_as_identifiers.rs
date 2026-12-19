use super::*;

#[test]
fn sqlite__select__keyword_abort_as_column() {
  assert_tree!(
    SqliteDialect,
    "SELECT abort, fail, exclusive FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordAbort "abort")
    (Comma ",")
    (Whitespace " ")
    (KeywordFail "fail")
    (Comma ",")
    (Whitespace " ")
    (KeywordExclusive "exclusive"))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn sqlite__select__keyword_query_plan_as_table_names() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM query, plan",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (KeywordQuery "query")))
    (Comma ",")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (KeywordPlan "plan")))))"#
  );
}
