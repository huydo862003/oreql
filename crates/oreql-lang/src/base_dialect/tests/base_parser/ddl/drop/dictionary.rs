use super::*;

#[test]
fn base__drop_dictionary__basic__should_parse() {
  assert_tree!(
    "DROP DICTIONARY my_dict",
    r#"(DropDictionaryStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDictionary "DICTIONARY")
  (Whitespace " ")
  (Identifier "my_dict"))"#
  );
}
