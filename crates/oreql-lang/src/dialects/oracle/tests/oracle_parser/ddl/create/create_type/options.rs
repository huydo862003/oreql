use super::*;

#[test]
fn oracle__create_type__or_replace__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE OR REPLACE TYPE address_t AS OBJECT (id NUMBER, name VARCHAR2(100))",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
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
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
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
