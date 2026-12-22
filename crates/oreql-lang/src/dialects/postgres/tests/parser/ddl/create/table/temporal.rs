use super::*;

/// CREATE TABLE with PERIOD FOR SYSTEM_TIME - ISO SQL T151 temporal table
#[test]
fn postgres__create_table__period_for_system_time__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id INT, start_time TIMESTAMP, end_time TIMESTAMP, PERIOD FOR SYSTEM_TIME (start_time, end_time))",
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
      (KeywordTimestamp "TIMESTAMP")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "end_time")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "PERIOD")
    (DataType))
  (ErrorNode
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (Identifier "SYSTEM_TIME")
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

/// CREATE TABLE with WITH SYSTEM VERSIONING - ISO SQL T151 temporal table
#[test]
fn postgres__create_table__with_system_versioning__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id INT) WITH SYSTEM VERSIONING",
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
  (SelectStatement
    (WithClause
      (Whitespace " ")
      (KeywordWith "WITH")
      (CommonTableExpressionClause
        (Whitespace " ")
        (KeywordSystem "SYSTEM")
        (SelectStatement
          (ErrorNode
            (Whitespace " ")
            (Identifier "VERSIONING")))))))"#
  );
}

/// CREATE TABLE with PERIOD FOR application-time - ISO SQL T181 application-time temporal table
#[test]
fn postgres__create_table__period_for_application_time__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id INT, valid_from DATE, valid_to DATE, PERIOD FOR valid_time (valid_from, valid_to))",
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
    (Identifier "valid_from")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "valid_to")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "PERIOD")
    (DataType))
  (ErrorNode
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (Identifier "valid_time")
    (Whitespace " ")
    (LParen "(")
    (Identifier "valid_from")
    (Comma ",")
    (Whitespace " ")
    (Identifier "valid_to")
    (RParen ")"))
  (RParen ")"))"#
  );
}
