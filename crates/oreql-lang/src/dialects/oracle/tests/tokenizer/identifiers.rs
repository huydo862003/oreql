use super::*;

#[test]
fn oracle__tokenizer__identifiers__double_quoted__should_tokenize() {
  assert_tree!(
    OracleDialect,
    "\"MY_COLUMN\"",
    r#"(ErrorNode
  (Identifier "\"MY_COLUMN\""))"#
  );
}
