use super::*;

/// IFNULL function call with two arguments
#[test]
fn mysql__function_calls__with_ifnull__should_parse() {
  assert_expression!(
    MysqlDialect,
    "IFNULL(a, b)",
    r#"(CallExpression
  (Identifier "IFNULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* COALESCE */

/// COALESCE with two arguments
#[test]
fn mysql__function_calls__coalesce__should_parse() {
  assert_expression!(
    MysqlDialect,
    "COALESCE(a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* NULLIF */

/// NULLIF with two arguments
#[test]
fn mysql__function_calls__nullif__should_parse() {
  assert_expression!(
    MysqlDialect,
    "NULLIF(a, b)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* IF */

/// IF function - IF is a recognized keyword
#[test]
fn mysql__function_calls__if__should_parse() {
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

/* GREATEST */

/// GREATEST with two arguments
#[test]
fn mysql__function_calls__greatest__should_parse() {
  assert_expression!(
    MysqlDialect,
    "GREATEST(a, b)",
    r#"(CallExpression
  (Identifier "GREATEST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* LEAST */

/// LEAST with two arguments
#[test]
fn mysql__function_calls__least__should_parse() {
  assert_expression!(
    MysqlDialect,
    "LEAST(a, b)",
    r#"(CallExpression
  (Identifier "LEAST")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* GROUP_CONCAT */

#[test]
fn mysql__expression__coalesce__should_parse() {
  assert_expression!(
    MysqlDialect,
    "COALESCE(a, b, NULL)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__ifnull__should_parse() {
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
fn mysql__if_func__should_parse() {
  assert_expression!(
    MysqlDialect,
    "IF(a > 0, 'pos', 'neg')",
    r#"(CallExpression
  (KeywordIf "IF")
  (LParen "(")
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'pos'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'neg'"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__coalesce_null_first__should_parse() {
  assert_expression!(
    MysqlDialect,
    "COALESCE(NULL, a, b)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (NullLiteral
    (KeywordNull "NULL"))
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
fn mysql__cast_as_bigint__should_parse() {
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

#[test]
fn mysql__cast_as_date__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CAST(x AS DATE)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__cast_as_boolean__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CAST(x AS BOOLEAN)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (RParen ")"))"#
  );
}
