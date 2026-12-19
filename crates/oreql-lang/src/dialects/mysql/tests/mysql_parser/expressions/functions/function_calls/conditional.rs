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
