use super::*;

#[test]
fn mysql__if__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "IF(cond, a, b)",
    r#"(CallExpression
  (KeywordIf "IF")
  (LParen "(")
  (Identifier "cond")
  (Comma ",")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn mysql__ifnull__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "IFNULL(a, 0)",
    r#"(CallExpression
  (Identifier "IFNULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__cast_as_bigint__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CAST(x AS BIGINT)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")"))"#
  );
}
