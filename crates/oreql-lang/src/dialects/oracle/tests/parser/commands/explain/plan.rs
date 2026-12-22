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

#[test]
fn oracle__explain__plan_set_statement__should_parse() {
  assert_tree!(
    OracleDialect,
    "EXPLAIN PLAN SET STATEMENT_ID = 1 FOR SELECT * FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordPlan "PLAN")
  (SetStatement
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (Identifier "STATEMENT_ID")
    (Whitespace " ")
    (Eq "=")
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (ErrorNode
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Star "*")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}

#[test]
fn oracle__explain__plan_into__should_parse() {
  assert_tree!(
    OracleDialect,
    "EXPLAIN PLAN INTO plan_table FOR SELECT * FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (Whitespace " ")
  (KeywordPlan "PLAN")
  (ErrorNode
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "plan_table")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (Star "*")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
