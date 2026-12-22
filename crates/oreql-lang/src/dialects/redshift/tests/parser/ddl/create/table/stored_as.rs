use super::*;

/// Redshift external table STORED AS clause wraps keyword and format name in a node
#[test]
fn redshift__create_table__stored_as__parquet__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL TABLE t (id INT) STORED AS PARQUET LOCATION 's3://bucket/key'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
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
      (KeywordInt "INT")))
  (RParen ")")
  (StoredAsProperty
    (Whitespace " ")
    (KeywordStoredAs "STORED AS")
    (Whitespace " ")
    (Identifier "PARQUET"))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'s3://bucket/key'"))))"#
  );
}
