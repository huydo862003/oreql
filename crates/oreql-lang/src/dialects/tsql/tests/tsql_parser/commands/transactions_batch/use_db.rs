use super::*;

#[test]
fn tsql__commands__use_database__should_parse() {
  assert_tree!(
    TsqlDialect,
    "USE app_db",
    r#"(UseStatement
  (KeywordUse "USE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "app_db")))"#
  );
}
