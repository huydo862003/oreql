use super::*;

#[test]
fn base__transactions__with_begin__should_parse() {
  assert_tree!(
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}

#[test]
fn base__transactions__with_begin_transaction__should_parse() {
  assert_tree!(
    "BEGIN TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn base__begin__other__should_parse() {
  assert_tree!(
    "BEGIN WORK",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}
