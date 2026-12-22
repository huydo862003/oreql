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

#[test]
fn base__drop_dictionary__if_exists__should_parse() {
  assert_tree!(
    "DROP DICTIONARY IF EXISTS old_dict",
    r#"(DropDictionaryStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDictionary "DICTIONARY")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "old_dict"))"#
  );
}
