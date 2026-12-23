use super::*;

/// CREATE TABLE with schema-qualified name
#[test]
fn mysql__create_table__schema_qualified__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE mydb.t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}
