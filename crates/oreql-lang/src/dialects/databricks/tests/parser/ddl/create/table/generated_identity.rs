use super::*;

/// Databricks `GENERATED ALWAYS AS IDENTITY` auto-increment column
#[test]
fn databricks__create_table__generated_always_as_identity__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE TABLE t (id BIGINT GENERATED ALWAYS AS IDENTITY)",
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
      (KeywordBigint "BIGINT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")))
  (RParen ")"))"#
  );
}
