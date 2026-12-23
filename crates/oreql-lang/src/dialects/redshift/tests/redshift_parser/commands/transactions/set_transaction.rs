use super::*;

#[test]
fn redshift__set_transaction__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET TRANSACTION ISOLATION LEVEL SERIALIZABLE",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "ISOLATION")
  (Whitespace " ")
  (KeywordLevel "LEVEL")
  (Whitespace " ")
  (Identifier "SERIALIZABLE"))"#
  );
}
