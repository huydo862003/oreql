use super::*;

#[test]
fn tsql__commands__reconfigure_with_override__should_parse() {
  assert_tree!(
    TsqlDialect,
    "RECONFIGURE WITH OVERRIDE",
    r#"(ReconfigureStatement
  (KeywordReconfigure "RECONFIGURE")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (Identifier "OVERRIDE")))"#
  );
}
