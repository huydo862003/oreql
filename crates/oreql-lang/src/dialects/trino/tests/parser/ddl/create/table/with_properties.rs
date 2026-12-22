use super::*;

/// Trino `CREATE TABLE ... WITH (format='PARQUET')` table properties
#[test]
fn trino__create_table__with_properties__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (id BIGINT) WITH (format='PARQUET')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")")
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
      (RParen ")"))))"#
  );
}
