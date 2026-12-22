use super::*;

/// SIMILAR TO is a PostgreSQL-specific pattern operator - MySQL does not support it
/// In MySQL, SIMILAR TO is not a registered infix operator, so the expression only captures the left operand
#[test]
fn mysql__parser__unsupported__similar_to__should_not_parse_as_similar_to_expression() {
  assert_expression!(
    MysqlDialect,
    "name SIMILAR TO '%smith%'",
    r#"(Identifier "name")"#
  );
}
