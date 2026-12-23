use super::*;

#[test]
fn redshift__create_table__distkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, name VARCHAR(100)) DISTKEY(id)",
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
  (RParen ")")
  (DistKeyProperty
    (Whitespace " ")
    (KeywordDistkey "DISTKEY")
    (LParen "(")
    (Identifier "id")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__create_table__diststyle__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) DISTSTYLE ALL",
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
  (RParen ")")
  (DiststyleProperty
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
}

#[test]
fn redshift__create_table__diststyle_even__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) DISTSTYLE EVEN",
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
  (RParen ")")
  (DiststyleProperty
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (Identifier "EVEN")))"#
  );
}

#[test]
fn redshift__create_table__diststyle_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, name VARCHAR(100)) DISTSTYLE KEY DISTKEY (id)",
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
  (RParen ")")
  (DiststyleProperty
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (KeywordKey "KEY"))
  (DistKeyProperty
    (Whitespace " ")
    (KeywordDistkey "DISTKEY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")))"#
  );
}

#[test]
fn redshift__create_table__distkey_none__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) DISTSTYLE NONE",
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
  (RParen ")")
  (DiststyleProperty
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (Identifier "NONE")))"#
  );
}

#[test]
fn redshift__create_table__diststyle_auto__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT) DISTSTYLE AUTO",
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
  (RParen ")")
  (DiststyleProperty
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (KeywordAuto "AUTO")))"#
  );
}

#[test]
fn redshift__create_table__column_distkey__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT DISTKEY, name VARCHAR(100))",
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
    (DistKeyConstraint
      (Whitespace " ")
      (KeywordDistkey "DISTKEY")))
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
fn redshift__create_table__temp_diststyle__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TEMP TABLE t (id INT) DISTSTYLE EVEN",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemp "TEMP")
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
  (RParen ")")
  (DiststyleProperty
    (Whitespace " ")
    (KeywordDiststyle "DISTSTYLE")
    (Whitespace " ")
    (Identifier "EVEN")))"#
  );
}
