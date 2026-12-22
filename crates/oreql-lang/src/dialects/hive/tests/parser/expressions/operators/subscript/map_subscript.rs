use super::*;

#[test]
fn hive__map_subscript__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "m['key']",
    r#"(SubscriptExpression
  (Identifier "m")
  (LBracket "[")
  (StringLiteral
    (String "'key'"))
  (RBracket "]"))"#
  );
}
