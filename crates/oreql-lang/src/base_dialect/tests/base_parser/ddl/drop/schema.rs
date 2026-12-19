use super::*;

#[test]
fn base__drop_schema__with_if_exists_and_cascade__should_parse() {
  assert_tree!(
    "DROP SCHEMA IF EXISTS s CASCADE",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (SchemaReference
    (Whitespace " ")
    (Identifier "s"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}
