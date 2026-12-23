use super::*;

#[test]
fn redshift__deallocate__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DEALLOCATE mystmt",
    r#"(DeallocateStatement
  (KeywordDeallocate "DEALLOCATE")
  (Whitespace " ")
  (Identifier "mystmt"))"#
  );
}

#[test]
fn redshift__deallocate__prepare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DEALLOCATE PREPARE mystmt",
    r#"(DeallocateStatement
  (KeywordDeallocate "DEALLOCATE")
  (Whitespace " ")
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "mystmt"))"#
  );
}
