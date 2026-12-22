use super::*;

#[test]
fn postgres__alter_index__rename__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER INDEX IF EXISTS myschema.old_idx RENAME TO new_idx",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "old_idx"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_idx")))"#
  );
}

#[test]
fn postgres__alter_index__rename__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER INDEX \"old_idx\" RENAME TO \"new_idx\"",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "\"old_idx\"")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "\"new_idx\"")))"#
  );
}
