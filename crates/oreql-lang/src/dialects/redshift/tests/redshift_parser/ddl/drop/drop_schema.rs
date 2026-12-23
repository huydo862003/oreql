use super::*;

#[test]
fn redshift__drop_schema__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP SCHEMA myschema",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn redshift__drop_schema__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP SCHEMA IF EXISTS myschema",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn redshift__drop_schema__cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP SCHEMA myschema CASCADE",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn redshift__drop_schema__restrict__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP SCHEMA myschema RESTRICT",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}
