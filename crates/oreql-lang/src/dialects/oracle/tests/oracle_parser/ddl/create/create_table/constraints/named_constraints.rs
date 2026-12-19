use super::*;

#[test]
fn oracle__create_table__named_pk_and_not_null__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE emp (id NUMBER NOT NULL, CONSTRAINT pk_emp PRIMARY KEY (id))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (PrimaryKeyConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "pk_emp"))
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

#[test]
fn oracle__create_table__named_check_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE emp (sal NUMBER, CONSTRAINT chk_sal CHECK (sal > 0))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "sal")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER")))
  (Comma ",")
  (CheckConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "chk_sal"))
    (Whitespace " ")
    (KeywordCheck "CHECK")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "sal")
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

#[test]
fn oracle__create_table__inline_named_column_constraints__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE emp (id NUMBER CONSTRAINT pk_emp PRIMARY KEY, email VARCHAR2(100) CONSTRAINT uq_email UNIQUE, sal NUMBER CONSTRAINT nn_sal NOT NULL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER"))
    (PrimaryKeyConstraint
      (ConstraintName
        (Whitespace " ")
        (KeywordConstraint "CONSTRAINT")
        (Whitespace " ")
        (Identifier "pk_emp"))
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (UniqueConstraint
      (ConstraintName
        (Whitespace " ")
        (KeywordConstraint "CONSTRAINT")
        (Whitespace " ")
        (Identifier "uq_email"))
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "sal")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER"))
    (NotNullConstraint
      (ConstraintName
        (Whitespace " ")
        (KeywordConstraint "CONSTRAINT")
        (Whitespace " ")
        (Identifier "nn_sal"))
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__create_table__deferrable_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE emp (id NUMBER, CONSTRAINT pk_emp PRIMARY KEY (id) DEFERRABLE INITIALLY DEFERRED)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "NUMBER")))
  (Comma ",")
  (PrimaryKeyConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "pk_emp"))
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "id")))
    (RParen ")")
    (Whitespace " ")
    (KeywordDeferrable "DEFERRABLE")
    (Whitespace " ")
    (KeywordInitially "INITIALLY")
    (Whitespace " ")
    (KeywordDeferred "DEFERRED"))
  (RParen ")"))"#
  );
}
