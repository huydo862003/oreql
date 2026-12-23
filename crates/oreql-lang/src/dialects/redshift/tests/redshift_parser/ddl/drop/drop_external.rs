use super::*;

#[test]
fn redshift__drop_external_table__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP TABLE s.t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "s")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn redshift__drop_external_schema__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP SCHEMA IF EXISTS ext_schema",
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
  (Identifier "ext_schema"))"#
  );
}
