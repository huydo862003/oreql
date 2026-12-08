use super::*;

/// CREATE TABLE with NOT NULL and DEFAULT column constraints
#[test]
fn not_null_and_default() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER NOT NULL, b TEXT DEFAULT 'x')",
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
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (StringLiteral
        (Whitespace " ")
        (String "'x'"))))
  (RParen ")"))"#
  );
}

/* default with expression */

/// CREATE TABLE with DEFAULT using parenthesized expression
#[test]
fn default_expression() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER DEFAULT (1 + 2))",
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
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (NumberLiteral
            (Number "1"))
          (Operator
            (Whitespace " ")
            (Plus "+"))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/* not null on conflict */

/// CREATE TABLE with NOT NULL and ON CONFLICT REPLACE clause
#[test]
fn not_null_on_conflict() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER NOT NULL ON CONFLICT REPLACE)",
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
      (KeywordNull "NULL")
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (KeywordConflict "CONFLICT")
      (Whitespace " ")
      (KeywordReplace "REPLACE")))
  (RParen ")"))"#
  );
}

/* unique constraint */

/// CREATE TABLE with UNIQUE column constraint
#[test]
fn unique_constraint() {
  assert_tree!(
    SqliteDialect,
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

/* check constraint */

/// CREATE TABLE with CHECK column constraint
#[test]
fn check_constraint() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER CHECK(a > 0))",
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
        (LParen "(")
        (BinaryExpression
          (ColumnReference
            (Identifier "a"))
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

/* collate constraint */

/// CREATE TABLE with COLLATE column constraint
#[test]
fn collate_constraint() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a TEXT COLLATE NOCASE)",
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
      (KeywordText "TEXT"))
    (CollateConstraint
      (Whitespace " ")
      (KeywordCollate "COLLATE")
      (Whitespace " ")
      (Identifier "NOCASE")))
  (RParen ")"))"#
  );
}

/* references constraint */

/// CREATE TABLE with REFERENCES column constraint
#[test]
fn references_constraint() {
  assert_tree!(
    SqliteDialect,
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
        (ColumnReference
          (Identifier "id")))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/* generated column */

/// CREATE TABLE with GENERATED ALWAYS AS column constraint
#[test]
fn generated_column() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a TEXT GENERATED ALWAYS AS (upper(b)) STORED)",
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
      (KeywordText "TEXT"))
    (GeneratedConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (FunctionCall
          (ColumnReference
            (Identifier "upper"))
          (LParen "(")
          (ColumnReference
            (Identifier "b"))
          (RParen ")"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordStored "STORED")))
  (RParen ")"))"#
  );
}
