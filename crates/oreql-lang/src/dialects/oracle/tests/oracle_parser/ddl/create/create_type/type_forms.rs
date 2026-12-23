use super::*;

#[test]
fn oracle__create_type__object__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TYPE address_t AS OBJECT (street VARCHAR2(100), city VARCHAR2(50))",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "address_t")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordObject "OBJECT")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "street")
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
    (Identifier "city")
    (DataType
      (Whitespace " ")
      (KeywordVarchar2 "VARCHAR2")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn oracle__create_type__varray__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TYPE numlist AS VARRAY(10) OF NUMBER",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "numlist")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "VARRAY")
  (LParen "(")
  (NumberLiteral
    (Number "10"))
  (RParen ")")
  (Whitespace " ")
  (KeywordOf "OF")
  (DataType
    (Whitespace " ")
    (KeywordNumber "NUMBER")))"#
  );
}

#[test]
fn oracle__create_type__table_of__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TYPE namelist AS TABLE OF VARCHAR2(50)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "namelist")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (KeywordOf "OF")
  (DataType
    (Whitespace " ")
    (KeywordVarchar2 "VARCHAR2")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "50"))
      (RParen ")"))))"#
  );
}
