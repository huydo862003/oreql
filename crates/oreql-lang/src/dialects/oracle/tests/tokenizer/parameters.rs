use super::*;

#[test]
fn oracle__tokenizer__parameters__colon_name__should_tokenize() {
  assert_tree!(
    OracleDialect,
    ":param_name",
    r#"(ErrorNode
  (Parameter ":param_name"))"#
  );
}
