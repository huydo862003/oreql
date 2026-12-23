use super::*;

#[test]
fn redshift__drop_model__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP MODEL IF EXISTS m",
    r#"(DropModelStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordModel "MODEL")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "m"))"#
  );
}
