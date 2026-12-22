use super::*;

/// T-SQL ALTER INDEX REBUILD WITH options
#[test]
fn tsql__alter_index__rebuild_with_options__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER INDEX idx ON t REBUILD WITH (ONLINE = ON)",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterRebuildClause
    (Whitespace " ")
    (KeywordRebuild "REBUILD")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (KeywordOnline "ONLINE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (RParen ")")))"#
  );
}

/// T-SQL ALTER INDEX REORGANIZE
#[test]
fn tsql__alter_index__reorganize__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER INDEX idx ON t REORGANIZE",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (Identifier "REORGANIZE"))"#
  );
}

/// T-SQL ALTER INDEX ALL ON table REBUILD
#[test]
fn tsql__alter_index__all_rebuild__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER INDEX ALL ON t REBUILD",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterRebuildClause
    (Whitespace " ")
    (KeywordRebuild "REBUILD")))"#
  );
}

/// T-SQL ALTER INDEX REBUILD
#[test]
fn tsql__alter_index__rebuild__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER INDEX idx ON t REBUILD",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterRebuildClause
    (Whitespace " ")
    (KeywordRebuild "REBUILD")))"#
  );
}

/// T-SQL ALTER INDEX DISABLE
#[test]
fn tsql__alter_index__disable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER INDEX idx ON t DISABLE",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterIndexDisableClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")))"#
  );
}
