use super::*;

#[test]
fn hive__coalesce__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__nvl__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "NVL(a, 0)",
    r#"(CallExpression
  (Identifier "NVL")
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
fn hive__if_func__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__nullif__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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

#[test]
fn hive__coalesce_null__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
