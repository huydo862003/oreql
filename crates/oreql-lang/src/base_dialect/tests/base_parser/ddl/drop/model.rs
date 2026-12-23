use super::*;

#[test]
fn base__drop_model__basic__should_parse() {
  assert_tree!(
    "DROP MODEL my_model",
    r#"(DropModelStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordModel "MODEL")
  (Whitespace " ")
  (Identifier "my_model"))"#
  );
}
