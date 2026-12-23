use super::*;

#[test]
fn oracle__collate__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "name COLLATE BINARY_CI",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (KeywordCollate "COLLATE"))
  (Whitespace " ")
  (Identifier "BINARY_CI"))"#
  );
}
