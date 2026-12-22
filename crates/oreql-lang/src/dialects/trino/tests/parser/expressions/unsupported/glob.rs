use super::*;

/// GLOB is a SQLite-specific pattern operator - Trino does not support it
/// Since GLOB is not registered as a keyword or infix operator, only the left operand is captured
#[test]
fn trino__expressions__unsupported__glob__should_not_parse_as_glob_expression() {
  assert_expression!(
    TrinoDialect,
    "name GLOB '*smith*'",
    r#"(Identifier "name")"#
  );
}
