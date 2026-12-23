use super::*;

#[test]
fn duckdb__alter_table__add_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE t ADD COLUMN age INTEGER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "age")
      (DataType
        (Whitespace " ")
        (KeywordInteger "INTEGER")))))"#
  );
}

#[test]
fn duckdb__alter_table__schema_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER TABLE myschema.t ADD COLUMN age INTEGER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t"))
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "age")
      (DataType
        (Whitespace " ")
        (KeywordInteger "INTEGER")))))"#
  );
}
