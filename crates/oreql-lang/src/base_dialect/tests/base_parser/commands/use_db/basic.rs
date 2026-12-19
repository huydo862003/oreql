use super::*;

#[test]
fn base__use_db__with_database_name__should_parse() {
  assert_tree!(
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}
