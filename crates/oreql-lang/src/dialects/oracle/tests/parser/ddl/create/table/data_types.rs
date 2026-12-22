use super::*;

/// Oracle dialect-specific data types
#[test]
fn oracle__create_table__data_types__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (num_col NUMBER(10, 2), b VARCHAR2(100), c CLOB, d DATE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "num_col")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordVarchar2 "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordClob "CLOB")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")"))"#
  );
}

/// Oracle extended data types: VARCHAR2, TIMESTAMP(fsp), RAW, BINARY_FLOAT
#[test]
fn oracle__create_table__extended_types__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (num_col NUMBER(10,2), str_col VARCHAR2(100), ts_col TIMESTAMP(6), raw_col RAW(16), float_col BINARY_FLOAT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "num_col")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Number "2"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "str_col")
    (DataType
      (Whitespace " ")
      (KeywordVarchar2 "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "ts_col")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "6"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "raw_col")
    (DataType
      (Whitespace " ")
      (Identifier "RAW")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "16"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "float_col")
    (DataType
      (Whitespace " ")
      (Identifier "BINARY_FLOAT")))
  (RParen ")"))"#
  );
}

/// Oracle ROWID, BOOLEAN, LONG, JSON types - all registered as keywords in Oracle tokenizer
#[test]
fn oracle__create_table__misc_types__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (a ROWID, b BOOLEAN, c LONG, d JSON)",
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
      (KeywordRowid "ROWID")))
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
      (KeywordLong "LONG")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordJson "JSON")))
  (RParen ")"))"#
  );
}

/// Oracle XMLType (Identifier) and VECTOR(n, FLOAT32) types
#[test]
fn oracle__create_table__xmltype_vector_types__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (a XMLTYPE, b VECTOR(128, FLOAT32))",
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
      (KeywordXmltype "XMLTYPE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordVector "VECTOR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "128"))
        (Comma ",")
        (Whitespace " ")
        (KeywordFloat32 "FLOAT32")
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Oracle NCHAR, BFILE, NCLOB, UROWID, ANYTYPE types
#[test]
fn oracle__create_table__oracle_specific_types__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (a NCHAR(10), b BFILE, c NCLOB, d UROWID(100))",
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
      (KeywordNchar "NCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (Identifier "BFILE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (Identifier "NCLOB")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (Identifier "UROWID")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "100"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// Oracle ANSI alias types: CHARACTER VARYING, NATIONAL CHARACTER, DOUBLE PRECISION, REAL, SMALLINT
#[test]
fn oracle__create_table__ansi_alias_types__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (a CHARACTER(10), b CHARACTER VARYING(50), c DOUBLE PRECISION, d REAL, e SMALLINT)",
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
      (KeywordCharacter "CHARACTER")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordCharacterVarying "CHARACTER VARYING")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordDoublePrecision "DOUBLE PRECISION")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "d")
    (DataType
      (Whitespace " ")
      (KeywordReal "REAL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "e")
    (DataType
      (Whitespace " ")
      (KeywordSmallint "SMALLINT")))
  (RParen ")"))"#
  );
}

/// Oracle SDO_GEOMETRY spatial type (parses as identifier)
#[test]
fn oracle__create_table__sdo_geometry_type__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (loc SDO_GEOMETRY)",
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
      (Identifier "SDO_GEOMETRY")))
  (RParen ")"))"#
  );
}

/// Oracle `CREATE TABLE t (id NUMBER, data JSON)` JSON column type (Oracle 21c)
///
/// Parses correctly - JSON is a recognized keyword/type
#[test]
fn oracle__create_table__json_column__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER, data JSON)",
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
      (KeywordJson "JSON")))
  (RParen ")"))"#
  );
}

/// Oracle `CREATE TABLE t (col VARRAY(5) OF VARCHAR2(100))` VARRAY column type
#[test]
fn oracle__create_table__varray_of_type__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (col VARRAY(5) OF VARCHAR2(100))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (Identifier "VARRAY")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "5"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordOf "OF")
      (DataType
        (Whitespace " ")
        (KeywordVarchar2 "VARCHAR2")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "100"))
          (RParen ")")))))
  (RParen ")"))"#
  );
}
