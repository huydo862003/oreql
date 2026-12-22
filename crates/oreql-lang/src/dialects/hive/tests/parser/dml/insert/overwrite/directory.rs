use super::*;

#[test]
fn hive__insert__overwrite_directory__should_parse() {
  assert_tree!(
    HiveDialect,
    "INSERT OVERWRITE DIRECTORY '/tmp/output' SELECT id FROM t",
    r#"(InsertOverwriteDirectoryStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordDirectory "DIRECTORY")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/output'"))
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
        (Identifier "t")))))"#
  );
}
