use super::*;

/// COLLATE expression for case insensitive comparison
#[test]
fn collate_nocase() {
  assert_expression!(
    SqliteDialect,
    "x COLLATE NOCASE",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (KeywordCollate "COLLATE"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "NOCASE")))"#
  );
}
