use super::*;

#[test]
fn tsql__explain__should_parse() {
  assert_tree!(
    TsqlDialect,
    "EXPLAIN SELECT * FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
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
        (Identifier "t")))))"#
  );
}

#[test]
fn tsql__describe__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn tsql__show_tables__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}

#[test]
fn tsql__analyze__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
