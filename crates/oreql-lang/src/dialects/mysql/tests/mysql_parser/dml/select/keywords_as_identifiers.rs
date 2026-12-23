use super::*;

/// Keywords plan, query usable as column names
#[test]
fn mysql__select__keyword_plan_query_as_columns__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT plan, query FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordPlan "plan")
      (Comma ",")
      (Whitespace " ")
      (KeywordQuery "query")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Keywords wait, program usable as column names
#[test]
fn mysql__select__keyword_wait_program_as_columns__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT wait, program FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordWait "wait")
      (Comma ",")
      (Whitespace " ")
      (KeywordProgram "program")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
