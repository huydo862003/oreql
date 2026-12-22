use super::*;

/// Trino VARBINARY column type
#[test]
fn trino__ddl__create_table__varbinary_col__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE TABLE t (b VARBINARY)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordVarbinary "VARBINARY")))
  (RParen ")"))"#
  );
}
