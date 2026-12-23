use super::*;

#[test]
fn postgres__ifnull__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "IFNULL(col, 0)",
    r#"(CallExpression
  (Identifier "IFNULL")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__gen_random_uuid__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "GEN_RANDOM_UUID()",
    r#"(CallExpression
  (Identifier "GEN_RANDOM_UUID")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__md5__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "MD5('hello')",
    r#"(CallExpression
  (Identifier "MD5")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (RParen ")"))"#
  );
}
