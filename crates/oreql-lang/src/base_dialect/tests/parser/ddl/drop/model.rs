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

#[test]
fn base__drop_model__if_exists__should_parse() {
  assert_tree!(
    "DROP MODEL IF EXISTS old_model",
    r#"(DropModelStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordModel "MODEL")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "old_model"))"#
  );
}
