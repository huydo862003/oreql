use super::*;

#[test]
fn mysql__use_database__should_parse() {
  assert_tree!(
    MysqlDialect,
    "USE app_db",
    r#"(UseStatement
  (KeywordUse "USE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "app_db")))"#
  );
}
