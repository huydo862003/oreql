use super::*;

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
