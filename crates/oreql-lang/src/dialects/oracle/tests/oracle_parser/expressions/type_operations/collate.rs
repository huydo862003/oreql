use super::*;

#[test]
fn oracle__expressions__collate__should_parse() {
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
