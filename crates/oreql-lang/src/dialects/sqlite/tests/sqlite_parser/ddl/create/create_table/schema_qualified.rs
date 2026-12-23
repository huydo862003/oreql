use super::*;

/// CREATE TABLE with schema-qualified name places the table in a named schema
#[test]
fn sqlite__create_table_statement__with_schema_qualified_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE main.t (a INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}
