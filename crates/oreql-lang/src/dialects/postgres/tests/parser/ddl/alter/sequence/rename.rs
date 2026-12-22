use super::*;

#[test]
fn postgres__alter_sequence__rename__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE \"old_seq\" RENAME TO \"new_seq\"",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "\"old_seq\"")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "\"new_seq\"")))"#
  );
}

#[test]
fn postgres__alter_sequence__rename__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE IF EXISTS myschema.seq RENAME TO new_seq",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "seq"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_seq")))"#
  );
}
