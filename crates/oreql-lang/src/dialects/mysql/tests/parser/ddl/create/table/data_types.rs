use super::*;

/// MySQL dialect-specific data types
#[test]
fn mysql__create_table__data_types__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (col1 MEDIUMINT, col2 TINYTEXT, col3 LONGTEXT, col4 JSON)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col1")
    (DataType
      (Whitespace " ")
      (KeywordMediumint "MEDIUMINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col2")
    (DataType
      (Whitespace " ")
      (KeywordTinytext "TINYTEXT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col3")
    (DataType
      (Whitespace " ")
      (KeywordLongtext "LONGTEXT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col4")
    (DataType
      (Whitespace " ")
      (KeywordJson "JSON")))
  (RParen ")"))"#
  );
}

/// MySQL UNSIGNED and ZEROFILL data type postfix modifiers
#[test]
fn mysql__create_table__unsigned_zerofill__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a TINYINT UNSIGNED, b INT ZEROFILL, c BIGINT UNSIGNED ZEROFILL)",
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
      (KeywordTinyint "TINYINT")
      (Whitespace " ")
      (KeywordUnsigned "UNSIGNED")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")
      (Whitespace " ")
      (KeywordZerofill "ZEROFILL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")
      (Whitespace " ")
      (KeywordUnsigned "UNSIGNED")
      (Whitespace " ")
      (KeywordZerofill "ZEROFILL")))
  (RParen ")"))"#
  );
}

/// MySQL BOOL/BOOLEAN aliases and INT type aliases
#[test]
fn mysql__create_table__type_aliases__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a BOOL, b BOOLEAN, c INT1, d INT2, e INT4, f INT8)",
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
      (KeywordBool "BOOL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (Identifier "INT1")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordInt2 "INT2")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordInt4 "INT4")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "f")
    (DataType
      (Whitespace " ")
      (KeywordInt8 "INT8")))
  (RParen ")"))"#
  );
}

/// MySQL CHARACTER VARYING(n) long form for VARCHAR
#[test]
fn mysql__create_table__character_varying__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (name CHARACTER VARYING(100))",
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
      (KeywordCharacterVarying "CHARACTER VARYING")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// MySQL spatial/geometry types
#[test]
fn mysql__create_table__spatial_types__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a GEOMETRY, b POINT, c LINESTRING, d POLYGON, e MULTIPOINT, f MULTILINESTRING, g MULTIPOLYGON)",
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
      (KeywordGeometry "GEOMETRY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordPoint "POINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordLinestring "LINESTRING")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordPolygon "POLYGON")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (Identifier "MULTIPOINT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "f")
    (DataType
      (Whitespace " ")
      (KeywordMultilinestring "MULTILINESTRING")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "g")
    (DataType
      (Whitespace " ")
      (KeywordMultipolygon "MULTIPOLYGON")))
  (RParen ")"))"#
  );
}

/// MySQL SERIAL alias: shorthand for BIGINT UNSIGNED AUTO_INCREMENT UNIQUE KEY
#[test]
fn mysql__create_table__serial_type__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id SERIAL)",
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
      (KeywordSerial "SERIAL")))
  (RParen ")"))"#
  );
}
