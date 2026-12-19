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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordRebuild "REBUILD"))"#
  );
}
