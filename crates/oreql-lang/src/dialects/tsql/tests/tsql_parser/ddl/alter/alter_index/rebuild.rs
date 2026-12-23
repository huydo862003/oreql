use super::*;

#[test]
fn tsql__alter_index__rebuild__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER INDEX ix_t_a ON t REBUILD",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ix_t_a")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterRebuildClause
    (Whitespace " ")
    (KeywordRebuild "REBUILD")))"#
  );
}

#[test]
fn tsql__alter_index__disable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER INDEX ix_t_a ON t DISABLE",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ix_t_a")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (TsqlAlterIndexDisableClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")))"#
  );
}

#[test]
fn tsql__alter_index__rebuild_with_options__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER INDEX ALL ON t REBUILD WITH (FILLFACTOR = 80)",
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
    (KeywordRebuild "REBUILD")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "FILLFACTOR")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "80")))
    (RParen ")")))"#
  );
}
