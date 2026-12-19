use super::*;

/// GROUP_CONCAT with separator argument
#[test]
fn mysql__function_calls__group_concat__should_parse() {
  assert_expression!(
    MysqlDialect,
    "GROUP_CONCAT(x, ',')",
    r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "','"))
  (RParen ")"))"#
  );
}

/* SUBSTR */
