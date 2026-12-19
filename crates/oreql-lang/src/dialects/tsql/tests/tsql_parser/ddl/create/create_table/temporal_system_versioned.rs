use super::*;

#[test]
fn tsql__create_table__temporal_system_versioned__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE dbo.emp (id INT PRIMARY KEY, ValidFrom DATETIME2 GENERATED ALWAYS AS ROW START NOT NULL, ValidTo DATETIME2 GENERATED ALWAYS AS ROW END NOT NULL, PERIOD FOR SYSTEM_TIME (ValidFrom, ValidTo)) WITH (SYSTEM_VERSIONING = ON (HISTORY_TABLE = dbo.emp_history))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "ValidFrom")
    (DataType
      (Whitespace " ")
      (Identifier "DATETIME2"))
    (GeneratedRowEventConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordRow "ROW")
      (Whitespace " ")
      (Identifier "START"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "ValidTo")
    (DataType
      (Whitespace " ")
      (Identifier "DATETIME2"))
    (GeneratedRowEventConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordRow "ROW")
      (Whitespace " ")
      (KeywordEnd "END"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (PeriodForSystemTimeClause
    (Whitespace " ")
    (KeywordPeriod "PERIOD")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordSystemTime "SYSTEM_TIME")
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "ValidFrom"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "ValidTo"))
    (RParen ")"))
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "SYSTEM_VERSIONING")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (CallExpression
          (Whitespace " ")
          (KeywordOn "ON")
          (Whitespace " ")
          (LParen "(")
          (BinaryExpression
            (Identifier "HISTORY_TABLE")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (DotExpression
              (Whitespace " ")
              (Identifier "dbo")
              (Dot ".")
              (Identifier "emp_history")))
          (RParen ")")))
      (RParen ")"))))"#
  );
}
