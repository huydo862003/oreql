use super::*;

#[test]
fn postgres__alter_table__enable_row_level_security__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE orders ENABLE ROW LEVEL SECURITY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "orders"))
  (RowLevelSecurityClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordLevel "LEVEL")
    (Whitespace " ")
    (KeywordSecurity "SECURITY")))"#
  );
}
