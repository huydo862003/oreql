use super::*;

#[test]
fn duckdb__install__extension__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSTALL httpfs",
    r#"(InstallStatement
  (KeywordInstall "INSTALL")
  (Whitespace " ")
  (Identifier "httpfs"))"#
  );
}

#[test]
fn duckdb__install__extension_string__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSTALL 'httpfs'",
    r#"(InstallStatement
  (KeywordInstall "INSTALL")
  (StringLiteral
    (Whitespace " ")
    (String "'httpfs'")))"#
  );
}

#[test]
fn duckdb__load__extension__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "LOAD httpfs",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (Identifier "httpfs"))"#
  );
}

#[test]
fn duckdb__load__extension_string__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "LOAD 'httpfs'",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (StringLiteral
    (Whitespace " ")
    (String "'httpfs'")))"#
  );
}
