use super::*;

#[test]
fn oracle__format__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "FORMAT(salary, 2)",
    r#"(CallExpression
  (KeywordFormat "FORMAT")
  (LParen "(")
  (Identifier "salary")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

/// CONVERT with USING - Oracle character set conversion
#[test]
fn oracle__convert__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "CONVERT(col USING utf8)",
    r#"(CallExpression
  (KeywordConvert "CONVERT")
  (LParen "(")
  (ConvertArgumentSpecialForm
    (Identifier "col")
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "utf8"))
  (RParen ")"))"#
  );
}
