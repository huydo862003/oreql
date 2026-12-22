use super::*;

/// Databricks `CREATE TABLE ... LOCATION '/path'` to specify table location
#[test]
fn databricks__create_table__with_location__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t USING DELTA LOCATION '/data/t'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (KeywordDelta "DELTA"))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'"))))"#
  );
}
