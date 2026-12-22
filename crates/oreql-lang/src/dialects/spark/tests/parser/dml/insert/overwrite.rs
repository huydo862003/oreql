use super::*;

/// Spark `INSERT OVERWRITE TABLE t SELECT ...` to overwrite all rows
#[test]
fn spark__insert_overwrite__select__should_parse() {
  assert_tree!(
    SparkDialect,
    "INSERT OVERWRITE TABLE events SELECT * FROM src",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IntoClause
    (Whitespace " ")
    (Identifier "events"))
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
        (Identifier "src")))))"#
  );
}
