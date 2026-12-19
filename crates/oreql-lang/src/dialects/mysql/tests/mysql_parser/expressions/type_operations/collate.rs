use super::*;

/// COLLATE expression
#[test]
fn mysql__collate__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "name COLLATE utf8mb4_general_ci",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (KeywordCollate "COLLATE"))
  (Whitespace " ")
  (Identifier "utf8mb4_general_ci"))"#
  );
}
