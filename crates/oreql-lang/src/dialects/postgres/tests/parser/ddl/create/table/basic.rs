use super::*;

/// CREATE TABLE with two columns
#[test]
fn postgres__create_table__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER, b TEXT)",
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
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_table__multi_col__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER, b TEXT, c BOOLEAN)",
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
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_table__with_primary_key__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id SERIAL, PRIMARY KEY (id))",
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
      (KeywordSerial "SERIAL")))
  (Comma ",")
  (PrimaryKeyConstraint
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// PostgreSQL CREATE TABLE TABLESPACE: assign table storage to a named tablespace
#[test]
fn postgres__create_table__tablespace__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id INT) TABLESPACE pg_default",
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
  (TablespaceProperty
    (Whitespace " ")
    (KeywordTablespace "TABLESPACE")
    (Whitespace " ")
    (Identifier "pg_default")))"#
  );
}

/// PostgreSQL CREATE UNLOGGED TABLE: table without WAL logging for better write performance
#[test]
fn postgres__create_table__unlogged__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE UNLOGGED TABLE t (id INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnlogged "UNLOGGED")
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
  (RParen ")"))"#
  );
}

/// CREATE TABLE column with COLLATE
#[test]
fn postgres__create_table__collate__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (col TEXT COLLATE \"C\")",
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
      (KeywordText "TEXT"))
    (CollateConstraint
      (Whitespace " ")
      (KeywordCollate "COLLATE")
      (Whitespace " ")
      (Identifier "\"C\"")))
  (RParen ")"))"#
  );
}

/// Postgres CREATE TABLE t OF type_name (typed table)
#[test]
fn postgres__create_table__of_type_basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t OF my_type",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "my_type")))"#
  );
}

/// Postgres CREATE TABLE t ... WITH OIDS (deprecated option)
#[test]
fn postgres__create_table__with_oids__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id INT) WITH OIDS",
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
  (WithOidsClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordOids "OIDS")))"#
  );
}
