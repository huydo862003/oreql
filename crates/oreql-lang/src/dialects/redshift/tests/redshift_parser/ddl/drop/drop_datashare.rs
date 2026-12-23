use super::*;

#[test]
fn redshift__drop_datashare__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP DATASHARE myshare",
    r#"(DropDatashareStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatashare "DATASHARE")
  (Whitespace " ")
  (Identifier "myshare"))"#
  );
}
