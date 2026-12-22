use super::*;

/// REGEXP - Hive regex match operator (alias for RLIKE)
#[test]
fn hive__regexp__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "col REGEXP '^[a-z]+'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordRegexp "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]+'")))"#
  );
}
