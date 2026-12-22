use super::*;

/// GLOB is a SQLite-specific pattern operator - MySQL does not support it
/// In MySQL, GLOB is not a registered infix operator, so the expression only captures the left operand
#[test]
fn mysql__parser__unsupported__glob__should_not_parse_as_glob_expression() {
  assert_expression!(
    MysqlDialect,
    "name GLOB '*smith*'",
    r#"(Identifier "name")"#
  );
}
