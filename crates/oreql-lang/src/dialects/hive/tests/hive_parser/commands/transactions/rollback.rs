use super::*;

#[test]
fn hive__transactions__rollback__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ROLLBACK"#,
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

#[test]
fn hive__transactions__rollback_transaction__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ROLLBACK TRANSACTION"#,
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn hive__transactions__rollback_work__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ROLLBACK WORK"#,
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}
