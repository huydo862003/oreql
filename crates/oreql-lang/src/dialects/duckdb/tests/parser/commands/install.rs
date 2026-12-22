use super::*;

#[test]
fn duckdb__install__spatial__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSTALL spatial",
    r#"(InstallStatement
  (KeywordInstall "INSTALL")
  (Whitespace " ")
  (Identifier "spatial"))"#
  );
}

#[test]
fn duckdb__install__json_string__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSTALL 'json'",
    r#"(InstallStatement
  (KeywordInstall "INSTALL")
  (StringLiteral
    (Whitespace " ")
    (String "'json'")))"#
  );
}
