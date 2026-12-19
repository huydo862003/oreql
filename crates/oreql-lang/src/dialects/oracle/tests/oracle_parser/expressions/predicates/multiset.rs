use super::*;

#[test]
fn oracle__expr__multiset_union__should_parse() {
  assert_expression!(
    OracleDialect,
    "col1 MULTISET UNION col2",
    r#"(MultisetExpression
  (Identifier "col1")
  (Whitespace " ")
  (KeywordMultiset "MULTISET")
  (Whitespace " ")
  (KeywordUnion "UNION")
  (Whitespace " ")
  (Identifier "col2"))"#
  );
}
