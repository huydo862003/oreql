use super::*;

#[test]
fn oracle__expr__is_a_set__should_parse() {
  assert_expression!(
    OracleDialect,
    "nested_col IS A SET",
    r#"(IsASetExpression
  (Identifier "nested_col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordA "A")
  (Whitespace " ")
  (KeywordSet "SET"))"#
  );
}
