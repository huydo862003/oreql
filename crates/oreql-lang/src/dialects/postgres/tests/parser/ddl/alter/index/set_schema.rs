use super::*;

#[test]
fn postgres__alter_index__set_schema_other__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER INDEX idx_email SET SCHEMA public",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_email")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordPublic "public")))"#
  );
}
