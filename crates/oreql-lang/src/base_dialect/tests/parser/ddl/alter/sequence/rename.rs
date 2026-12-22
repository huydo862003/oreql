use super::*;

#[test]
fn base__alter_sequence__rename__should_parse() {
  assert_tree!(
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

#[test]
fn base__alter_sequence__rename_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE sales.inv_seq RENAME TO sales.invoice_seq",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "inv_seq"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "sales")
      (Dot ".")
      (Identifier "invoice_seq"))))"#
  );
}
