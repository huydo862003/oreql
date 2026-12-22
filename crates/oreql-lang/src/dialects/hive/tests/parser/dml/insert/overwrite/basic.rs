use super::*;

#[test]
fn hive__insert__overwrite__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT OVERWRITE TABLE t SELECT id FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IntoClause
    (Whitespace " ")
    (Identifier "t"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}
