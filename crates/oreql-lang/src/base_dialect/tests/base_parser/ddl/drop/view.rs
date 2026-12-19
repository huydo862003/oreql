use super::*;

#[test]
fn base__drop_view__should_parse() {
  assert_tree!(
    "DROP VIEW v",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (TableReference
    (Whitespace " ")
    (Identifier "v")))"#
  );
}
