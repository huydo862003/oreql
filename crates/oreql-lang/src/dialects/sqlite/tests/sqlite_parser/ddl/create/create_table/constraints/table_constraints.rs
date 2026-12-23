use super::*;

/// CREATE TABLE with composite PRIMARY KEY table constraint
#[test]
fn sqlite__create_table__composite_primary_key__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, b INTEGER, PRIMARY KEY (a, b))",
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
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (PrimaryKeyConstraint
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "a"))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "b"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/* unique table constraint */

/// CREATE TABLE with UNIQUE table constraint
#[test]
fn sqlite__create_table__unique_table_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, UNIQUE (a))",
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
  (UniqueConstraint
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

/* check table constraint */

/// CREATE TABLE with CHECK table constraint
#[test]
fn sqlite__create_table__check_table_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, CHECK (a > 0))",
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
      (RParen ")")))
  (RParen ")"))"#
  );
}

/* foreign key constraint */

/// CREATE TABLE with FOREIGN KEY table constraint
#[test]
fn sqlite__create_table__foreign_key_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, b INTEGER, FOREIGN KEY (a) REFERENCES other(id))",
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
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ForeignKeyConstraint
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "a"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "other")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/* foreign key with actions */

/// CREATE TABLE with FOREIGN KEY including ON DELETE CASCADE and ON UPDATE SET NULL
#[test]
fn sqlite__create_table__foreign_key_with_actions__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, FOREIGN KEY (a) REFERENCES other(id) ON DELETE CASCADE ON UPDATE SET NULL)",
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
  (ForeignKeyConstraint
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "a"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "other")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))
      (OnUpdateAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordUpdate "UPDATE")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (KeywordNull "NULL"))))
  (RParen ")"))"#
  );
}

/* named constraint */

/// CREATE TABLE with named CONSTRAINT on PRIMARY KEY
#[test]
fn sqlite__create_table__named_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, CONSTRAINT pk PRIMARY KEY (a))",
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
