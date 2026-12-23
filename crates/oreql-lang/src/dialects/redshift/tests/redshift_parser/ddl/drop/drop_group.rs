use super::*;

#[test]
fn redshift__drop_group__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP GROUP mygroup",
    r#"(DropGroupStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup"))"#
  );
}
