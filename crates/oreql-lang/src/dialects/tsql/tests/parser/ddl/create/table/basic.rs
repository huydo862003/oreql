use super::*;

#[test]
fn tsql__create_table__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (a INT)",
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
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

/// T-SQL CREATE TABLE ... ON PRIMARY (filegroup name)
#[test]
fn tsql__create_table__on_primary__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT) ON PRIMARY",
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
  (RParen ")")
  (FilegroupProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordPrimary "PRIMARY")))"#
  );
}

/// T-SQL CREATE TABLE local temp table with # prefix
#[test]
fn tsql__create_table__local_temp__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE #temp (id INT)",
    r##"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "#temp")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"##
  );
}

/// T-SQL CREATE TABLE global temp table with ## prefix
#[test]
fn tsql__create_table__global_temp__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE ##global_temp (id INT)",
    r###"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "##global_temp")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"###
  );
}

/// T-SQL WITH (DATA_COMPRESSION = PAGE)
#[test]
fn tsql__create_table__data_compression__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT) WITH (DATA_COMPRESSION = PAGE)",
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
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "DATA_COMPRESSION")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (Whitespace " ")
        (Identifier "PAGE"))
      (RParen ")"))))"#
  );
}

/// T-SQL CREATE TABLE WITH DATA_COMPRESSION row compression option
#[test]
fn tsql__create_table__data_compression_row__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT) WITH (DATA_COMPRESSION = ROW)",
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
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "DATA_COMPRESSION")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (RowExpression
          (Whitespace " ")
          (KeywordRow "ROW")))
      (RParen ")"))))"#
  );
}

/// T-SQL CREATE TABLE ... TEXTIMAGE_ON filegroup
#[test]
fn tsql__create_table__textimage_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col NTEXT) TEXTIMAGE_ON [PRIMARY]",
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
      (KeywordNtext "NTEXT")))
  (RParen ")")
  (FilegroupProperty
    (Whitespace " ")
    (KeywordTextimageOn "TEXTIMAGE_ON")
    (Whitespace " ")
    (Identifier "[PRIMARY]")))"#
  );
}

/// T-SQL CREATE TABLE ... FILESTREAM_ON filegroup - table-level filestream placement
#[test]
fn tsql__create_table__filestream_on__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col VARBINARY(MAX) FILESTREAM) FILESTREAM_ON [fs_fg]",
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
      (KeywordVarbinary "VARBINARY")
      (DataTypeParameter
        (LParen "(")
        (Identifier "MAX")
        (RParen ")")))
    (Whitespace " ")
    (KeywordFilestream "FILESTREAM"))
  (RParen ")")
  (FilegroupProperty
    (Whitespace " ")
    (KeywordFilestreamOn "FILESTREAM_ON")
    (Whitespace " ")
    (Identifier "[fs_fg]")))"#
  );
}

/// T-SQL `JSON` JSON type (SQL Server 2025 / Azure SQL preview) - parses correctly
#[test]
fn tsql__create_table__json_type__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT, data JSON)",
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
    (KeywordData "data")
    (DataType
      (Whitespace " ")
      (KeywordJson "JSON")))
  (RParen ")"))"#
  );
}

/// T-SQL `WITH (DATA_DELETION = ON (FILTER_COLUMN = col, RETENTION_PERIOD = n DAYS))` (Azure SQL Edge)
#[test]
fn tsql__create_table__data_retention() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col INT, ts DATE) WITH (DATA_DELETION = ON (FILTER_COLUMN = ts, RETENTION_PERIOD = 7 DAYS))",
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
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "ts")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "DATA_DELETION")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (CallExpression
          (Whitespace " ")
          (KeywordOn "ON")
          (Whitespace " ")
          (LParen "(")
          (BinaryExpression
            (Identifier "FILTER_COLUMN")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (Whitespace " ")
            (Identifier "ts"))
          (Comma ",")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "RETENTION_PERIOD")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (UnaryExpression
              (NumberLiteral
                (Whitespace " ")
                (Number "7"))
              (Whitespace " ")
              (KeywordDays "DAYS")))
          (RParen ")")))
      (RParen ")"))))"#
  );
}

/// T-SQL CREATE TABLE AS FileTable with FILETABLE_DIRECTORY option
#[test]
fn tsql__create_table__filetable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t AS FileTable WITH (FILETABLE_DIRECTORY = 'dir')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "FileTable")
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
          (String "'dir'")))
      (RParen ")"))))"#
  );
}

/// T-SQL CREATE TABLE inline CLUSTERED COLUMNSTORE index
#[test]
fn tsql__create_table__inline_cci__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT, INDEX idx CLUSTERED COLUMNSTORE)",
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
  (InlineIndexDefinition
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (KeywordClustered "CLUSTERED")
    (Whitespace " ")
    (KeywordColumnstore "COLUMNSTORE")
    (RParen ")")))"#
  );
}
