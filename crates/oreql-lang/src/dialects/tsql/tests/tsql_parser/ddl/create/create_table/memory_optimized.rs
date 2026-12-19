use super::*;

#[test]
fn tsql__create_table__memory_optimized__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE dbo.fast_t (id INT NOT NULL PRIMARY KEY NONCLUSTERED) WITH (MEMORY_OPTIMIZED = ON, DURABILITY = SCHEMA_AND_DATA)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "fast_t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")
      (Whitespace " ")
      (KeywordNonclustered "NONCLUSTERED")))
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "MEMORY_OPTIMIZED")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (Whitespace " ")
        (KeywordOn "ON"))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "DURABILITY")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (Whitespace " ")
        (Identifier "SCHEMA_AND_DATA"))
      (RParen ")"))))"#
  );
}
