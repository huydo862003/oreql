use super::*;

/// Oracle CREATE TABLE CONSTRAINT NAME PRIMARY KEY - inline named constraint
#[test]
fn oracle__create_table__named_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id INT CONSTRAINT pk_id PRIMARY KEY)",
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
        (Identifier "pk_id"))
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}

/// Oracle CREATE TABLE GENERATED ALWAYS AS IDENTITY - identity column
#[test]
fn oracle__create_table__identity_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER GENERATED ALWAYS AS IDENTITY)",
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
      (KeywordNumber "NUMBER"))
    (GeneratedIdentityConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (KeywordIdentity "IDENTITY")))
  (RParen ")"))"#
  );
}

/// Oracle DEFERRABLE INITIALLY DEFERRED constraint option
#[test]
fn oracle__create_table__deferrable_constraint__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id INT, CONSTRAINT fk_id FOREIGN KEY (id) REFERENCES t2 (id) DEFERRABLE INITIALLY DEFERRED)",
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
  (ForeignKeyConstraint
    (ConstraintName
      (Whitespace " ")
      (KeywordConstraint "CONSTRAINT")
      (Whitespace " ")
      (Identifier "fk_id"))
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "id"))
    (RParen ")")
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "t2")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (DeferrabilityClause
        (Whitespace " ")
        (KeywordDeferrable "DEFERRABLE"))
      (InitiallyClause
        (Whitespace " ")
        (KeywordInitially "INITIALLY")
        (Whitespace " ")
        (KeywordDeferred "DEFERRED"))))
  (RParen ")"))"#
  );
}

/// Oracle CREATE TABLE column INVISIBLE
#[test]
fn oracle__create_table__column_invisible__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id INT INVISIBLE, name VARCHAR2(100))",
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
    (VisibilityConstraint
      (Whitespace " ")
      (KeywordInvisible "INVISIBLE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar2 "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Oracle CREATE TABLE column GENERATED ALWAYS AS VIRTUAL
#[test]
fn oracle__create_table__column_generated_virtual__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (a INT, b INT GENERATED ALWAYS AS (a * 2) VIRTUAL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordA "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (KeywordA "a")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")"))
      (Whitespace " ")
      (KeywordVirtual "VIRTUAL")))
  (RParen ")"))"#
  );
}

/// Oracle CREATE TABLE column COLLATE constraint
#[test]
fn oracle__create_table__col_collate__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (name VARCHAR2(100) COLLATE BINARY_CI)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar2 "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")")))
    (CollateConstraint
      (Whitespace " ")
      (KeywordCollate "COLLATE")
      (Whitespace " ")
      (Identifier "BINARY_CI")))
  (RParen ")"))"#
  );
}

/// Oracle column `ANNOTATIONS (name)` option
#[test]
fn oracle__create_table__col_annotations__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER ANNOTATIONS (Primary_Key))",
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
      (KeywordNumber "NUMBER"))
    (OracleAnnotationsClause
      (Whitespace " ")
      (KeywordAnnotations "ANNOTATIONS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "Primary_Key")
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// Oracle `col JSON FORMAT OSON` JSON column with format specifier
#[test]
fn oracle__create_table__json_format_oson__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER, data JSON FORMAT OSON)",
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
      (KeywordNumber "NUMBER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordData "data")
    (DataType
      (Whitespace " ")
      (KeywordJson "JSON")
      (Whitespace " ")
      (KeywordFormat "FORMAT")
      (Whitespace " ")
      (Identifier "OSON")))
  (RParen ")"))"#
  );
}

/// Oracle column option `RESERVABLE` (application container)
#[test]
fn oracle__create_table__reservable_col__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER RESERVABLE)",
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
      (KeywordNumber "NUMBER"))
    (Whitespace " ")
    (KeywordReservable "RESERVABLE"))
  (RParen ")"))"#
  );
}
