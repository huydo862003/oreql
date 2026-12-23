use super::*;

/// CREATE TABLE with NOT NULL and DEFAULT column constraints
#[test]
fn sqlite__create_table__not_null_and_default__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER NOT NULL, b TEXT DEFAULT 'x')",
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
fn sqlite__create_table__default_expression__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER DEFAULT (1 + 2))",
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
fn sqlite__create_table__not_null_on_conflict__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER NOT NULL ON CONFLICT REPLACE)",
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
