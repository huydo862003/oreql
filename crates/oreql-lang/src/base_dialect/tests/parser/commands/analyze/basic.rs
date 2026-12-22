use super::*;

#[test]
fn base__analyze__with_table__should_parse() {
  assert_tree!(
    "ANALYZE users",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "users"))"#
  );
}

#[test]
fn base__analyze__schema_qualified__should_parse() {
  assert_tree!(
    "ANALYZE myschema.orders",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "orders")))"#
  );
}

#[test]
fn base__analyze__multi_table__should_parse() {
  assert_tree!(
    "ANALYZE products, categories",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "products")
  (Comma ",")
  (Whitespace " ")
  (Identifier "categories"))"#
  );
}
