use super::*;

#[test]
fn duckdb__create_table__not_null__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (id INTEGER NOT NULL)",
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
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_table__default_value__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (status VARCHAR DEFAULT 'active')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "status")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (StringLiteral
        (Whitespace " ")
        (String "'active'"))))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_table__primary_key_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (id INTEGER PRIMARY KEY)",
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
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_table__unique_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (email VARCHAR UNIQUE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR"))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_table__check_constraint__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (age INTEGER CHECK (age >= 0))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "age")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER"))
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "age")
          (Operator
            (Whitespace " ")
            (Gte ">="))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_table__multiple_constraints__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TABLE t (id INTEGER PRIMARY KEY, name VARCHAR NOT NULL, age INTEGER DEFAULT 0)",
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
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "age")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (RParen ")"))"#
  );
}
