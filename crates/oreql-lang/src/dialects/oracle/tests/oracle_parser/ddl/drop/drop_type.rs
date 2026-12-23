use super::*;

#[test]
fn oracle__drop_type__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP TYPE address_t",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "address_t"))"#
  );
}
