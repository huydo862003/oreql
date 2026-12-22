use super::*;

#[test]
fn postgres__drop_dictionary__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DICTIONARY my_dict",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "DICTIONARY")
    (Whitespace " ")
    (Identifier "my_dict")))"#
  );
}

#[test]
fn postgres__drop_dictionary__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DICTIONARY IF EXISTS old_dict",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "DICTIONARY")
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (Whitespace " ")
    (Identifier "old_dict")))"#
  );
}
