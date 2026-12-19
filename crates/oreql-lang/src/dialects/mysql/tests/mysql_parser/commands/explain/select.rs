use super::*;

#[test]
fn mysql__explain_select__should_parse() {
  assert_tree!(
    MysqlDialect,
    "EXPLAIN SELECT * FROM users",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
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
          (Identifier "users"))))))"#
  );
}
