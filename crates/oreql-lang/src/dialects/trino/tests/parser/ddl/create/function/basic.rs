use super::*;

/// Trino CREATE FUNCTION f(x type) RETURNS type RETURN expr (SQL inline UDF)
#[test]
fn trino__create_function__sql_udf__should_parse() {
  // basic RETURN expr
  assert_tree!(
    TrinoDialect,
    "CREATE FUNCTION f(x bigint) RETURNS bigint RETURN x * 2",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordBigint "bigint")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordBigint "bigint"))
  (ReturnStatement
    (Whitespace " ")
    (KeywordReturn "RETURN")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Star "*"))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
  // OR REPLACE with schema qualification
  assert_tree!(
    TrinoDialect,
    "CREATE OR REPLACE FUNCTION my_schema.f(x bigint) RETURNS bigint RETURN x * 2",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (DotExpression
    (Whitespace " ")
    (Identifier "my_schema")
    (Dot ".")
    (Identifier "f"))
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordBigint "bigint")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordBigint "bigint"))
  (ReturnStatement
    (Whitespace " ")
    (KeywordReturn "RETURN")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Star "*"))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))))"#
  );
}
