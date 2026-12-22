use super::*;

#[test]
fn sqlite__create_table__basic__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER)",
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
  (RParen ")"))"#
  );
}

/// SQLite CREATE TABLE with AUTOINCREMENT column and AS SELECT
#[test]
fn sqlite__create_table__autoincrement_and_ctas__should_parse() {
  // AUTOINCREMENT
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (id INTEGER PRIMARY KEY AUTOINCREMENT)",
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
      (KeywordInteger "INTEGER"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY"))
    (AutoIncrementConstraint
      (Whitespace " ")
      (KeywordAutoincrement "AUTOINCREMENT")))
  (RParen ")"))"#
  );
  // CREATE TABLE AS SELECT (CTAS)
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t AS SELECT id FROM src",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "src")))))"#
  );
}

/// SQLite CREATE TABLE WITHOUT ROWID - stores the table without an implicit rowid column
#[test]
fn sqlite__create_table__without_rowid__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER PRIMARY KEY) WITHOUT ROWID",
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
      (KeywordInteger "INTEGER"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (WithoutRowidProperty
    (Whitespace " ")
    (KeywordWithout "WITHOUT")
    (Whitespace " ")
    (KeywordRowid "ROWID")))"#
  );
}

/// SQLite CREATE TABLE column PRIMARY KEY ASC
#[test]
fn sqlite__create_table__pk_asc__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (id INTEGER PRIMARY KEY ASC)",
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
      (KeywordInteger "INTEGER"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")
      (Whitespace " ")
      (KeywordAsc "ASC")))
  (RParen ")"))"#
  );
}

/// SQLite CREATE TABLE STRICT - enforces strict type checking on column values (SQLite 3.37+)
#[test]
fn sqlite__create_table__strict__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, b TEXT) STRICT",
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
  (RParen ")")
  (StrictProperty
    (Whitespace " ")
    (KeywordStrict "STRICT")))"#
  );
}

/// SQLite CREATE TABLE WITHOUT ROWID combined with STRICT
#[test]
fn sqlite__create_table__without_rowid_strict__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER PRIMARY KEY) WITHOUT ROWID, STRICT",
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
      (KeywordInteger "INTEGER"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (WithoutRowidProperty
    (Whitespace " ")
    (KeywordWithout "WITHOUT")
    (Whitespace " ")
    (KeywordRowid "ROWID"))
  (Comma ",")
  (StrictProperty
    (Whitespace " ")
    (KeywordStrict "STRICT")))"#
  );
}
