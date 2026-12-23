use super::*;

#[test]
fn redshift__execute__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "EXECUTE mystmt(1)",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (Identifier "mystmt")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (RParen ")"))"#
  );
}
