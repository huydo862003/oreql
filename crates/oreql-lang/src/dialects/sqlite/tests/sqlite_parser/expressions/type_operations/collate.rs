use super::*;

/// COLLATE expression for case insensitive comparison
#[test]
fn sqlite__collate_nocase__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x COLLATE NOCASE",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (KeywordCollate "COLLATE"))
  (Whitespace " ")
  (Identifier "NOCASE"))"#
  );
}
