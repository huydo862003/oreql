use super::*;

#[test]
fn tsql__create_table__filetable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE dbo.docs AS FILETABLE WITH (FILETABLE_DIRECTORY = 'docs')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "docs"))
  (Whitespace " ")
  (KeywordAs "AS")
  (TableReference
    (Whitespace " ")
    (Identifier "FILETABLE"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "FILETABLE_DIRECTORY")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'docs'")))
      (RParen ")"))))"#
  );
}

#[test]
fn tsql__create_table__column_features_and_inline_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE dbo.t (id UNIQUEIDENTIFIER ROWGUIDCOL, doc VARBINARY(MAX) FILESTREAM, extra NVARCHAR(100) SPARSE NULL, email NVARCHAR(100) MASKED WITH (FUNCTION = 'email()'), name NVARCHAR(50) COLLATE Latin1_General_CI_AS, INDEX ix_name NONCLUSTERED (name))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (Identifier "UNIQUEIDENTIFIER"))
    (Whitespace " ")
    (KeywordRowguidcol "ROWGUIDCOL"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "doc")
    (DataType
      (Whitespace " ")
      (KeywordVarbinary "VARBINARY")
      (DataTypeParameter
        (LParen "(")
        (Identifier "MAX")
        (RParen ")")))
    (Whitespace " ")
    (KeywordFilestream "FILESTREAM"))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "extra")
    (DataType
      (Whitespace " ")
      (KeywordNvarchar "NVARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (Whitespace " ")
    (KeywordSparse "SPARSE")
    (NullConstraint
      (Whitespace " ")
      (KeywordNull "NULL")))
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
    (MaskedConstraint
      (Whitespace " ")
      (KeywordMasked "MASKED")
      (Whitespace " ")
      (KeywordWith "WITH")
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (KeywordFunction "FUNCTION")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'email()'")))
      (RParen ")")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordNvarchar "NVARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")")))
    (CollateConstraint
      (Whitespace " ")
      (KeywordCollate "COLLATE")
      (Whitespace " ")
      (Identifier "Latin1_General_CI_AS")))
  (Comma ",")
  (InlineIndexDefinition
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "ix_name")
    (Whitespace " ")
    (KeywordNonclustered "NONCLUSTERED")
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "name"))
    (RParen ")"))
  (RParen ")"))"#
  );
}
