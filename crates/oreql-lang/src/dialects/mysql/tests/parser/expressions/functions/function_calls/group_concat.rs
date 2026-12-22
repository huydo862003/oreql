use super::*;

/// MySQL GROUP_CONCAT basic aggregate
#[test]
fn mysql__group_concat__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "GROUP_CONCAT(col)",
    r#"(CallExpression
  (Identifier "GROUP_CONCAT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
