use super::*;

#[test]
fn redshift__create_table__primary_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT PRIMARY KEY, name VARCHAR(100))",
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
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__unique__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, email VARCHAR(255) UNIQUE)",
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
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "255"))
        (RParen ")")))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__references__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE orders (id INT, customer_id INT REFERENCES customers(id))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "orders")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "customer_id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "customers")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__named_constraint__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT CONSTRAINT pk PRIMARY KEY)",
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
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (ConstraintName
        (Whitespace " ")
        (KeywordConstraint "CONSTRAINT")
        (Whitespace " ")
        (Identifier "pk"))
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__check_constraint__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, age INT CHECK (age > 0))",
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
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "age")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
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
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
