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

#[test]
fn oracle__alter_session__set_timezone__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SESSION SET TIME_ZONE = '+05:30'",
    r#"(AlterSessionStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "TIME_ZONE")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'+05:30'")))"#
  );
}
