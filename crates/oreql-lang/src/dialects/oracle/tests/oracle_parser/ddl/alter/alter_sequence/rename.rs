use super::*;

#[test]
fn oracle__alter_sequence__restart__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SEQUENCE seq1 RESTART",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterSequenceRestartClause
    (Whitespace " ")
    (KeywordRestart "RESTART")))"#
  );
}

#[test]
fn oracle__alter_sequence__restart_with__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SEQUENCE seq1 RESTART WITH 100",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterSequenceRestartClause
    (Whitespace " ")
    (KeywordRestart "RESTART")
    (Whitespace " ")
    (KeywordWith "WITH")
    (NumberLiteral
      (Whitespace " ")
      (Number "100"))))"#
  );
}

#[test]
fn oracle__alter_sequence__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SEQUENCE seq RENAME TO seq2",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "seq2")))"#
  );
}

#[test]
fn oracle__alter_sequence__increment_by__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SEQUENCE seq1 INCREMENT BY 5",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterSequenceIncrementByClause
    (Whitespace " ")
    (KeywordIncrement "INCREMENT")
    (Whitespace " ")
    (KeywordBy "BY")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}
