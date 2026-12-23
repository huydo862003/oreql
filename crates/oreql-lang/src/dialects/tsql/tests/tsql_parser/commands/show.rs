use super::*;

#[test]
fn tsql__show__tables__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
