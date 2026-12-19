use super::*;

/// EXPLAIN with a DELETE statement
#[test]
fn postgres__explain__delete__should_parse() {
  assert_tree!(
    PostgresDialect,
    "EXPLAIN DELETE FROM t",
    r#"(ExplainStatement
  (KeywordExplain "EXPLAIN")
  (DeleteStatement
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))))))"#
  );
}
