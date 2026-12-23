use super::*;

#[test]
fn redshift__create_datashare__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE DATASHARE myshare",
    r#"(CreateDatashareStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatashare "DATASHARE")
  (Whitespace " ")
  (Identifier "myshare"))"#
  );
}

#[test]
fn redshift__create_datashare__set_publicly_accessible__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE DATASHARE myshare SET PUBLICLYACCESSIBLE TRUE",
    r#"(CreateDatashareStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatashare "DATASHARE")
  (Whitespace " ")
  (Identifier "myshare")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "PUBLICLYACCESSIBLE")
  (Whitespace " ")
  (KeywordTrue "TRUE"))"#
  );
}
