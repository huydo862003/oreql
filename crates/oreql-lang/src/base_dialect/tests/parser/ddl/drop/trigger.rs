use super::*;

#[test]
fn base__drop_trigger__basic__should_parse() {
  assert_tree!(
    "DROP TRIGGER trg",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "trg"))"#
  );
}

#[test]
fn base__drop_trigger__if_exists__should_parse() {
  assert_tree!(
    "DROP TRIGGER IF EXISTS trg",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "trg"))"#
  );
}

#[test]
fn base__drop_trigger__cascade__should_parse() {
  assert_tree!(
    "DROP TRIGGER tr_audit ON orders CASCADE",
    r#"(DropTriggerStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "tr_audit")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "orders")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
