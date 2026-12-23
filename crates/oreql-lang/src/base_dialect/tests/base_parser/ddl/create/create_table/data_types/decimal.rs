use super::*;

#[test]
fn base__create_table__numeric_precision_scale__should_parse() {
  assert_tree!(
    "CREATE TABLE t (amount NUMERIC(10, 2))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "amount")
    (DataType
      (Whitespace " ")
      (KeywordNumeric "NUMERIC")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// DECIMAL(p, s) column type - ISO SQL E011-01 exact numeric type
#[test]
fn base__create_table__decimal_precision_scale__should_parse() {
  assert_tree!(
    "CREATE TABLE t (price DECIMAL(10, 2))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "price")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "DECIMAL")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_table__dec_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (price DEC(10, 2))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "price")
    (DataType
      (Whitespace " ")
      (KeywordDec "DEC")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// NUMBER alias - distinct kind from DECIMAL
#[test]
fn base__create_table__number_column__should_parse() {
  assert_tree!(
    "CREATE TABLE t (amount NUMBER(18, 4))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "amount")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "18"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "4"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
