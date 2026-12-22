use super::*;

/// T-SQL computed column: col AS expr [PERSISTED]
#[test]
fn tsql__create_table__computed_column__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT, total AS price * qty PERSISTED)",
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
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "total")
    (DataType)
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordAs "AS")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "price")
        (Operator
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (Identifier "qty"))
      (Whitespace " ")
      (KeywordPersisted "PERSISTED")))
  (RParen ")"))"#
  );
}

/// T-SQL IDENTITY(seed, step) column constraint for auto-increment
#[test]
fn tsql__create_table__identity_column__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT IDENTITY(1, 1))",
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
      (KeywordInt "INT"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")
      (TupleExpression
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// T-SQL SPARSE column attribute
#[test]
fn tsql__create_table__sparse__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (a INT SPARSE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (Whitespace " ")
    (KeywordSparse "SPARSE"))
  (RParen ")"))"#
  );
}

/// T-SQL ROWGUIDCOL column attribute
#[test]
fn tsql__create_table__rowguidcol__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id UNIQUEIDENTIFIER ROWGUIDCOL)",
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
      (KeywordUniqueidentifier "UNIQUEIDENTIFIER"))
    (Whitespace " ")
    (KeywordRowguidcol "ROWGUIDCOL"))
  (RParen ")"))"#
  );
}

/// T-SQL MASKED WITH (FUNCTION = 'default()') dynamic data masking column attribute
#[test]
fn tsql__create_table__masked__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (a INT MASKED WITH (FUNCTION = 'default()'))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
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
          (String "'default()'")))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// T-SQL CREATE TABLE column MASKED WITH email() data masking function
#[test]
fn tsql__create_table__masked_with__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (email VARCHAR(100) MASKED WITH (FUNCTION = 'email()'))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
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
  (RParen ")"))"#
  );
}

/// T-SQL FILESTREAM column attribute for VARBINARY(MAX)
#[test]
fn tsql__create_table__filestream_col__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (a VARBINARY(MAX) FILESTREAM)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordVarbinary "VARBINARY")
      (DataTypeParameter
        (LParen "(")
        (Identifier "MAX")
        (RParen ")")))
    (Whitespace " ")
    (KeywordFilestream "FILESTREAM"))
  (RParen ")"))"#
  );
}

/// T-SQL column COLLATE collation_name
#[test]
fn tsql__create_table__column_collate__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col NVARCHAR(100) COLLATE SQL_Latin1_General_CP1_CI_AS)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordNvarchar "NVARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (CollateConstraint
      (Whitespace " ")
      (KeywordCollate "COLLATE")
      (Whitespace " ")
      (Identifier "SQL_Latin1_General_CP1_CI_AS")))
  (RParen ")"))"#
  );
}

/// T-SQL CREATE TABLE temporal column GENERATED ALWAYS AS ROW START
#[test]
fn tsql__create_table__generated_always_row_start__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT, start_time DATETIME2 GENERATED ALWAYS AS ROW START)",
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
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "start_time")
    (DataType
      (Whitespace " ")
      (KeywordDatetime2 "DATETIME2"))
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
      (KeywordStart "START")))
  (RParen ")"))"#
  );
}

/// T-SQL CREATE TABLE with temporal PERIOD FOR SYSTEM_TIME
#[test]
fn tsql__create_table__period_for_system_time__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT, start_time DATETIME2, end_time DATETIME2, PERIOD FOR SYSTEM_TIME (start_time, end_time))",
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
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "start_time")
    (DataType
      (Whitespace " ")
      (KeywordDatetime2 "DATETIME2")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "end_time")
    (DataType
      (Whitespace " ")
      (KeywordDatetime2 "DATETIME2")))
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
    (Identifier "start_time")
    (Comma ",")
    (Whitespace " ")
    (Identifier "end_time")
    (RParen ")"))
  (RParen ")"))"#
  );
}
