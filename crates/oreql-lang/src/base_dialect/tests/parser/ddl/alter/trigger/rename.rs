use super::*;

#[test]
fn base__alter_trigger__rename__should_parse() {
  assert_tree!(
    "ALTER TRIGGER my_trigger RENAME TO new_trigger",
    r#"(AlterTriggerStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "my_trigger")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_trigger")))"#
  );
}

#[test]
fn base__alter_trigger__rename_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER TRIGGER sales.tr_orders RENAME TO sales.tr_order_audit",
    r#"(AlterTriggerStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "tr_orders"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "sales")
      (Dot ".")
      (Identifier "tr_order_audit"))))"#
  );
}
