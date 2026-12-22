use super::*;

#[test]
fn hive__insert__multi_overwrite__should_parse() {
  assert_tree!(
    HiveDialect,
    "FROM src INSERT OVERWRITE TABLE t1 SELECT a INSERT OVERWRITE TABLE t2 SELECT b",
    r#"(MultiInsertStatement
  (FromClause
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "src")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t1")
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t2")
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "b"))))"#
  );
}
