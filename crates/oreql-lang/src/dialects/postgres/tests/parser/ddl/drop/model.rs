use super::*;

#[test]
fn postgres__drop_model__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP MODEL my_model",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "MODEL")
    (Whitespace " ")
    (Identifier "my_model")))"#
  );
}

#[test]
fn postgres__drop_model__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP MODEL IF EXISTS old_model",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "MODEL")
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (Whitespace " ")
    (Identifier "old_model")))"#
  );
}
