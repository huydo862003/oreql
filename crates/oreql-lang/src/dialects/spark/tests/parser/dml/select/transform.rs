use super::*;

/// Spark `SELECT TRANSFORM(col1, col2) USING 'script.py' AS (out1 STRING, out2 INT) FROM t`
#[test]
fn spark__dml__transform_using__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT TRANSFORM(col1, col2) USING 'script.py' AS (out1 STRING, out2 INT) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (HiveStreamingSelectList
      (Whitespace " ")
      (KeywordTransform "TRANSFORM")
      (LParen "(")
      (Identifier "col1")
      (Comma ",")
      (Whitespace " ")
      (Identifier "col2")
      (RParen ")")
      (Whitespace " ")
      (KeywordUsing "USING")
      (StringLiteral
        (Whitespace " ")
        (String "'script.py'"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "out1")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING"))
      (Comma ",")
      (Whitespace " ")
      (Identifier "out2")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
