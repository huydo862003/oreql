use super::*;

#[test]
fn tsql__declare__and_set_variable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DECLARE @x INT = 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Parameter "@x")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}
