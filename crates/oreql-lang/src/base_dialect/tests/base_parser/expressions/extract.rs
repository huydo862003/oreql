use super::*;

/// EXTRACT function
#[test]
fn base__extract__extract_expression__should_parse() {
  assert_expression!(
    "EXTRACT(YEAR FROM d)",
    r#"(ExtractExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (Identifier "YEAR")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "d")
  (RParen ")"))"#
  );
}
