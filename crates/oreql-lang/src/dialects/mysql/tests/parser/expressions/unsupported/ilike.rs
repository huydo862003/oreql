use super::*;

/// ILIKE is a PostgreSQL-specific case-insensitive LIKE operator - MySQL uses LIKE with case-insensitive collations instead
/// In MySQL, ILIKE is not a registered infix operator, so the expression only captures the left operand
#[test]
fn mysql__parser__unsupported__ilike__should_not_parse_as_ilike_expression() {
  assert_expression!(
    MysqlDialect,
    "name ILIKE '%smith%'",
    r#"(Identifier "name")"#
  );
}
