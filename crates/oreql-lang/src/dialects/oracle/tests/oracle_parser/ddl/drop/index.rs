use super::*;

#[test]
fn oracle__drop_index__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP INDEX idx_emp_name",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (TableReference
    (Whitespace " ")
    (Identifier "idx_emp_name")))"#
  );
}
