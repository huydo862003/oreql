use super::*;

#[test]
fn mysql__lpad__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "LPAD(col, 10, '0')",
    r#"(CallExpression
  (Identifier "LPAD")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'0'"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__repeat__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "REPEAT('x', 5)",
    r#"(CallExpression
  (Identifier "REPEAT")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "5"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__md5__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "MD5('hello')",
    r#"(CallExpression
  (Identifier "MD5")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (RParen ")"))"#
  );
}

/// MySQL NULLIF(x, y): return NULL if x equals y
#[test]
fn mysql__nullif__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "NULLIF(a, 0)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// MySQL FIND_IN_SET(val, 'a,b,c'): find value in SET column
#[test]
fn mysql__find_in_set__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "FIND_IN_SET('b', 'a,b,c')",
    r#"(CallExpression
  (Identifier "FIND_IN_SET")
  (LParen "(")
  (StringLiteral
    (String "'b'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a,b,c'"))
  (RParen ")"))"#
  );
}

/// MySQL BIT_AND/BIT_OR/BIT_XOR bitwise aggregates
#[test]
fn mysql__bit_aggregates__should_parse() {
  assert_expression!(
    MysqlDialect,
    "BIT_AND(col)",
    r#"(CallExpression
  (Identifier "BIT_AND")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// MySQL WEIGHT_STRING(str) weighted string for collation comparison
#[test]
fn mysql__weight_string__should_parse() {
  assert_expression!(
    MysqlDialect,
    "WEIGHT_STRING(col)",
    r#"(CallExpression
  (Identifier "WEIGHT_STRING")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// MySQL JSON_ARRAYAGG / JSON_OBJECTAGG JSON aggregation functions
#[test]
fn mysql__json_aggregates__should_parse() {
  assert_expression!(
    MysqlDialect,
    "JSON_ARRAYAGG(col)",
    r#"(CallExpression
  (Identifier "JSON_ARRAYAGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
