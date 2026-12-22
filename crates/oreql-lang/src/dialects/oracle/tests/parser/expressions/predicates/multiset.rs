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

#[test]
fn oracle__multiset__except__should_parse() {
  assert_expression!(
    OracleDialect,
    "a MULTISET EXCEPT b",
    r#"(MultisetExpression
  (KeywordA "a")
  (Whitespace " ")
  (KeywordMultiset "MULTISET")
  (Whitespace " ")
  (KeywordExcept "EXCEPT")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn oracle__multiset__intersect__should_parse() {
  assert_expression!(
    OracleDialect,
    "a MULTISET INTERSECT b",
    r#"(MultisetExpression
  (KeywordA "a")
  (Whitespace " ")
  (KeywordMultiset "MULTISET")
  (Whitespace " ")
  (KeywordIntersect "INTERSECT")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
