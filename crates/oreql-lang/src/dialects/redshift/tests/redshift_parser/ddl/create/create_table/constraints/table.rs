use super::*;

#[test]
fn redshift__create_table__table_level_primary_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, name VARCHAR(100), PRIMARY KEY (id))",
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
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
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

#[test]
fn redshift__create_table__table_level_unique__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (a INT, b INT, UNIQUE (a, b))",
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
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (UniqueConstraint
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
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

#[test]
fn redshift__create_table__table_level_foreign_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, fk INT, FOREIGN KEY (fk) REFERENCES other(id))",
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
    (Identifier "fk")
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
      (Identifier "fk"))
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

#[test]
fn redshift__create_table__multiple_named_constraints__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT CONSTRAINT pk PRIMARY KEY, name VARCHAR(100) CONSTRAINT uq UNIQUE NOT NULL)",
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
        (RParen ")")))
    (UniqueConstraint
      (ConstraintName
        (Whitespace " ")
        (KeywordConstraint "CONSTRAINT")
        (Whitespace " ")
        (Identifier "uq"))
      (Whitespace " ")
      (KeywordUnique "UNIQUE"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (RParen ")"))"#
  );
}
