use super::*;

/// Trino `CREATE TABLE ... WITH (...) AS SELECT ...` CTAS with table properties
#[test]
fn trino__create_table__ctas_with_properties__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t WITH (format='PARQUET') AS SELECT id FROM src",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "format")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'PARQUET'")))
      (RParen ")")))
  (Whitespace " ")
  (KeywordAs "AS")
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
