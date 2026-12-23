use super::*;

#[test]
fn oracle__drop_view__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP VIEW emp_view",
    r#"(DropViewStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "emp_view"))"#
  );
}
