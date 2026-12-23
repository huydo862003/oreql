use super::*;

#[test]
fn mysql__use__database__should_parse() {
  assert_tree!(
    MysqlDialect,
    "USE app_db",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "app_db"))"#
  );
}
