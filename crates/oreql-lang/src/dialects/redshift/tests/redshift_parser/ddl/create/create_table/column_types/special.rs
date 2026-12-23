use super::*;

#[test]
fn redshift__create_table__super_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, data SUPER)",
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
    (KeywordData "data")
    (DataType
      (Whitespace " ")
      (KeywordSuper "SUPER")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__varbyte_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (id INT, raw VARBYTE(100))",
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
    (Identifier "raw")
    (DataType
      (Whitespace " ")
      (KeywordVarbyte "VARBYTE")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__varbyte_param_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (b VARBYTE(16))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordVarbyte "VARBYTE")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "16"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__geography_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (loc GEOGRAPHY)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "loc")
    (DataType
      (Whitespace " ")
      (KeywordGeography "GEOGRAPHY")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__geometry_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (loc GEOMETRY)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "loc")
    (DataType
      (Whitespace " ")
      (KeywordGeometry "GEOMETRY")))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__create_table__timezoneoid_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE TABLE t (tz TIMEZONEOID)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "tz")
    (DataType
      (Whitespace " ")
      (Identifier "TIMEZONEOID")))
  (RParen ")"))"#
  );
}
