use super::*;

#[test]
fn hive__array_index__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "arr[0]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (NumberLiteral
    (Number "0"))
  (RBracket "]"))"#
  );
}
