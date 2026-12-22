use super::*;

/// DuckDB CREATE TABLE table-level PK and named constraints
#[test]
fn duckdb__create_table__table_constraints__should_parse() {
  // table-level PRIMARY KEY
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (id INT, PRIMARY KEY (id))",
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

/// DuckDB CREATE TABLE named table-level CHECK constraint
#[test]
fn duckdb__create_table__table_check_constraint__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a INT, CONSTRAINT chk CHECK (a > 0))",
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
      (KeywordInt "INT")))
  (Comma ",")
  (CheckConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "chk"))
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

/// DuckDB CREATE TABLE table-level FOREIGN KEY
#[test]
fn duckdb__create_table__table_foreign_key__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (a INT, FOREIGN KEY (a) REFERENCES t2(id))",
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
      (KeywordInt "INT")))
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
      (Identifier "t2")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")))
  (RParen ")"))"#
  );
}
