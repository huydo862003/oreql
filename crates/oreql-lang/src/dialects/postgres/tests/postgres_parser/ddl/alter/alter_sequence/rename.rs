use super::*;

#[test]
fn postgres__alter_sequence__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER SEQUENCE myseq RENAME TO newseq",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newseq")))"#
  );
}
