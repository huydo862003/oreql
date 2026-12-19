use super::*;

#[test]
fn oracle__alter_session__set_nls_date_format__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SESSION SET NLS_DATE_FORMAT = 'YYYY-MM-DD'",
    r#"(AlterSessionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "NLS_DATE_FORMAT")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'")))"#
  );
}
