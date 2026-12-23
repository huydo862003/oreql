use super::*;

#[test]
fn oracle__drop_schema__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP SCHEMA hr CASCADE",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "hr")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
