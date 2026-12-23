use super::*;

/// CREATE TABLE with composite PRIMARY KEY table constraint
#[test]
fn mysql__create_table__composite_primary_key__should_parse() {
  assert_tree!(
    MysqlDialect,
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

/// CREATE TABLE with UNIQUE table constraint
#[test]
fn mysql__create_table__unique_table_constraint__should_parse() {
  assert_tree!(
    MysqlDialect,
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

/// CREATE TABLE with FOREIGN KEY table constraint
#[test]
fn mysql__create_table__foreign_key_constraint__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INTEGER, FOREIGN KEY (a) REFERENCES other(id))",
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
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// CREATE TABLE with CHECK table constraint
#[test]
fn mysql__create_table__check_table_constraint__should_parse() {
  assert_tree!(
    MysqlDialect,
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
