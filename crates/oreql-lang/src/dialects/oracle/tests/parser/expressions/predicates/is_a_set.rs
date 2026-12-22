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

#[test]
fn oracle__is_a_set__col__should_parse() {
  assert_expression!(
    OracleDialect,
    "a IS A SET",
    r#"(IsASetExpression
  (KeywordA "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordA "A")
  (Whitespace " ")
  (KeywordSet "SET"))"#
  );
}

#[test]
fn oracle__is_not_a_set__should_parse() {
  assert_expression!(
    OracleDialect,
    "b IS NOT A SET",
    r#"(IsExpression
  (Identifier "b")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordA "A"))"#
  );
}
