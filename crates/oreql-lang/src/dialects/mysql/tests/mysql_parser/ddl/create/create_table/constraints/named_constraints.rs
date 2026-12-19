use super::*;

/// CREATE TABLE with named PRIMARY KEY constraint
#[test]
fn mysql__named_primary_key_constraint() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (CONSTRAINT pk PRIMARY KEY (id))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (PrimaryKeyConstraint
    (ConstraintName
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "pk"))
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "id")))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// CREATE TABLE with named UNIQUE constraint
#[test]
fn mysql__named_unique_constraint() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT, CONSTRAINT uq UNIQUE (a))",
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
      (KeywordInt "INT")))
  (Comma ",")
  (UniqueConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "uq"))
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "a")))
    (RParen ")"))
  (RParen ")"))"#
  );
}
