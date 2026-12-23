use super::*;

#[test]
fn oracle__explain__plan_for__should_parse() {
  assert_tree!(
    OracleDialect,
    "EXPLAIN PLAN FOR SELECT * FROM emp",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordPlan "PLAN")
  (Whitespace " ")
  (KeywordFor "FOR")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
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
        (Identifier "emp")))))"#
  );
}
