use super::*;

/// NOT NULL column constraint
#[test]
fn postgres__create_table__column_not_null__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER NOT NULL)",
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
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (RParen ")"))"#
  );
}

/// DEFAULT with literal value
#[test]
fn postgres__create_table__column_default_literal__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER DEFAULT 0)",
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
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (RParen ")"))"#
  );
}

/// UNIQUE column constraint
#[test]
fn postgres__create_table__column_unique__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER UNIQUE)",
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
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (RParen ")"))"#
  );
}

/// PRIMARY KEY column constraint
#[test]
fn postgres__create_table__column_primary_key__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id INTEGER PRIMARY KEY)",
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
      (KeywordInt "INTEGER"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}

/// CHECK column constraint
#[test]
fn postgres__create_table__column_check__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER CHECK (a > 0))",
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
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// REFERENCES (FK) column constraint
#[test]
fn postgres__create_table__column_references__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER REFERENCES other(id))",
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
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "other"))
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// GENERATED ALWAYS AS IDENTITY column constraint (Postgres-specific)
#[test]
fn postgres__create_table__column_generated_always_as_identity__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (id INTEGER GENERATED ALWAYS AS IDENTITY)",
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
      (KeywordInt "INTEGER"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")))
  (RParen ")"))"#
  );
}
