use super::*;

/// T-SQL CREATE TABLE with SYSTEM_VERSIONING = ON in WITH clause
#[test]
fn tsql__create_table__system_versioning__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col INT) WITH (SYSTEM_VERSIONING = ON)",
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
        (Whitespace " ")
        (KeywordOn "ON"))
      (RParen ")"))))"#
  );
}

/// T-SQL CREATE TABLE WITH SYSTEM_VERSIONING nested history table option
#[test]
fn tsql__create_table__system_versioning_nested__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT) WITH (SYSTEM_VERSIONING = ON (HISTORY_TABLE = dbo.hist))",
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
              (Identifier "hist")))
          (RParen ")")))
      (RParen ")"))))"#
  );
}

/// T-SQL CREATE TABLE with MEMORY_OPTIMIZED = ON in WITH clause
#[test]
fn tsql__create_table__memory_optimized__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col INT) WITH (MEMORY_OPTIMIZED = ON, DURABILITY = SCHEMA_AND_DATA)",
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

/// T-SQL WITH (MEMORY_OPTIMIZED = ON, DURABILITY = SCHEMA_ONLY) - in-memory schema-only table
#[test]
fn tsql__create_table__memory_optimized_schema_only__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col INT) WITH (MEMORY_OPTIMIZED = ON, DURABILITY = SCHEMA_ONLY)",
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
        (Identifier "SCHEMA_ONLY"))
      (RParen ")"))))"#
  );
}

/// T-SQL memory-optimized HASH index - `HASH` is not a keyword - `(col) WITH (BUCKET_COUNT=n)`
/// lands in ErrorNode (parser gap)
#[test]
fn tsql__create_table__memory_optimized_hash_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT NOT NULL, INDEX idx NONCLUSTERED HASH (id) WITH (BUCKET_COUNT = 1024)) WITH (MEMORY_OPTIMIZED = ON)",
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
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (InlineIndexDefinition
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (KeywordNonclustered "NONCLUSTERED")
    (Whitespace " ")
    (Identifier "HASH")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (Identifier "BUCKET_COUNT")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Number "1024")
    (RParen ")"))
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "MEMORY_OPTIMIZED")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (Whitespace " ")
        (KeywordOn "ON"))
      (RParen ")"))))"#
  );
}

/// T-SQL CREATE TABLE with LEDGER = ON in WITH clause
#[test]
fn tsql__create_table__ledger__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (col INT) WITH (LEDGER = ON)",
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
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "LEDGER")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (Whitespace " ")
        (KeywordOn "ON"))
      (RParen ")"))))"#
  );
}

/// T-SQL CREATE TABLE WITH LEDGER nested APPEND_ONLY option
#[test]
fn tsql__create_table__ledger_nested__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT) WITH (LEDGER = ON (APPEND_ONLY = ON))",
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
        (Identifier "LEDGER")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (CallExpression
          (Whitespace " ")
          (KeywordOn "ON")
          (Whitespace " ")
          (LParen "(")
          (BinaryExpression
            (Identifier "APPEND_ONLY")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (Whitespace " ")
            (KeywordOn "ON"))
          (RParen ")")))
      (RParen ")"))))"#
  );
}

/// T-SQL WITH (LEDGER = ON (LEDGER_VIEW = ..., APPEND_ONLY = ON)) - ledger table (SQL 2022+)
#[test]
fn tsql__create_table__ledger_on_with_view__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE t (id INT) WITH (LEDGER = ON (LEDGER_VIEW = s.v, APPEND_ONLY = ON))",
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
        (Identifier "LEDGER")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (CallExpression
          (Whitespace " ")
          (KeywordOn "ON")
          (Whitespace " ")
          (LParen "(")
          (BinaryExpression
            (Identifier "LEDGER_VIEW")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (DotExpression
              (Whitespace " ")
              (Identifier "s")
              (Dot ".")
              (Identifier "v")))
          (Comma ",")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "APPEND_ONLY")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (Whitespace " ")
            (KeywordOn "ON"))
          (RParen ")")))
      (RParen ")"))))"#
  );
}
