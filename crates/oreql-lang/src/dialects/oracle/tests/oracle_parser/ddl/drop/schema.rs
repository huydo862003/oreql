use super::*;

#[test]
fn oracle__drop_schema__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP SCHEMA hr CASCADE",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "hr"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
