use super::*;

#[test]
fn tsql__create_table__named_default_column_constraint__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (status INT CONSTRAINT df_status DEFAULT 0)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "status")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (DefaultConstraint
      (ConstraintName
        (Whitespace " ")
        (KeywordConstraint "CONSTRAINT")
        (Whitespace " ")
        (Identifier "df_status"))
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (RParen ")"))"#
  );
}
