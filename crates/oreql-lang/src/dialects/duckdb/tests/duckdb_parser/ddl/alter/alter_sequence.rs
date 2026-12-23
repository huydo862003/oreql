use super::*;

#[test]
fn duckdb__alter_sequence__increment_by__should_parse() {
  assert_tree!(
    DuckdbDialect,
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

#[test]
fn duckdb__alter_sequence__restart_with__should_parse() {
  assert_tree!(
    DuckdbDialect,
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
fn duckdb__alter_sequence__owned_by__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER SEQUENCE seq1 OWNED BY t.id",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterSequenceOwnedByClause
    (Whitespace " ")
    (KeywordOwned "OWNED")
    (Whitespace " ")
    (KeywordBy "BY")
    (DotExpression
      (Whitespace " ")
      (Identifier "t")
      (Dot ".")
      (Identifier "id"))))"#
  );
}

#[test]
fn duckdb__alter_sequence__rename__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ALTER SEQUENCE seq1 RENAME TO seq2",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq1")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "seq2")))"#
  );
}
