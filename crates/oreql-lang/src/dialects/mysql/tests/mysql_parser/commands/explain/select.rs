use super::*;

#[test]
fn mysql__explain__select__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXPLAIN SELECT * FROM users",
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
        (Identifier "users")))))"#
  );
}
