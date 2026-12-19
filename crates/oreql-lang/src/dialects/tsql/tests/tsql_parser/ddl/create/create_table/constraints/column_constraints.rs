use super::*;

#[test]
fn tsql__create_table__column_constraints__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT NOT NULL PRIMARY KEY, email NVARCHAR(100) UNIQUE, active BIT DEFAULT 1)",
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
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordNvarchar "NVARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "active")
    (DataType
      (Whitespace " ")
      (KeywordBit "BIT"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (RParen ")"))"#
  );
}
