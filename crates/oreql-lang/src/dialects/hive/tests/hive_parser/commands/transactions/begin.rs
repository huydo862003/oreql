use super::*;

#[test]
fn hive__transactions__begin__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"BEGIN"#,
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}

#[test]
fn hive__transactions__begin_transaction__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"BEGIN TRANSACTION"#,
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn hive__transactions__begin_work__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"BEGIN WORK"#,
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}
