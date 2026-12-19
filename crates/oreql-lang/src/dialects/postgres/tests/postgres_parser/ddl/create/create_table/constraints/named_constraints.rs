use super::*;

/// Named column-level PRIMARY KEY constraint
#[test]
fn postgres__create_table__named_column_primary_key__should_parse() {
  assert_tree!(
    PostgresDialect,
    r#"CREATE TABLE "foo" ("id" INTEGER NOT NULL PRIMARY KEY)"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "\"foo\""))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "\"id\"")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}

/// Named table-level CONSTRAINT with FOREIGN KEY and REFERENCES
#[test]
fn postgres__create_table__named_foreign_key_table_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    r#"CREATE TABLE "Track" (CONSTRAINT "PK_Track" FOREIGN KEY ("TrackId") REFERENCES "Artist"("ArtistId"))"#,
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "\"Track\""))
  (Whitespace " ")
  (LParen "(")
  (ForeignKeyConstraint
    (ConstraintName
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "\"PK_Track\""))
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "\"TrackId\"")))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "\"Artist\""))
      (LParen "(")
      (OrderedExpression
        (ColumnReference
          (Identifier "\"ArtistId\"")))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Named CONSTRAINT with PRIMARY KEY table constraint
#[test]
fn postgres__create_table__named_primary_key_table_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER, CONSTRAINT pk PRIMARY KEY (a))",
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
      (KeywordInt "INTEGER")))
  (Comma ",")
  (PrimaryKeyConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "pk"))
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "a"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// Named CONSTRAINT with UNIQUE table constraint
#[test]
fn postgres__create_table__named_unique_table_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER, CONSTRAINT uq_a UNIQUE (a))",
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
      (KeywordInt "INTEGER")))
  (Comma ",")
  (UniqueConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "uq_a"))
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "a"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// Named CONSTRAINT with CHECK table constraint
#[test]
fn postgres__create_table__named_check_table_constraint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (a INTEGER, CONSTRAINT chk_a CHECK (a > 0))",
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
      (KeywordInt "INTEGER")))
  (Comma ",")
  (CheckConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "chk_a"))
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
      (RParen ")")))
  (RParen ")"))"#
  );
}
