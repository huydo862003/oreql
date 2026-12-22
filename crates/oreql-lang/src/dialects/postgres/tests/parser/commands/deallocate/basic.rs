use super::*;

/// DEALLOCATE PREPARE name - ISO SQL dynamic SQL
#[test]
fn postgres__deallocate__with_prepare__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DEALLOCATE PREPARE stmt",
    r#"(ErrorNode
  (Identifier "DEALLOCATE")
  (Whitespace " ")
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt"))"#
  );
}

/// DEALLOCATE name: without PREPARE keyword
#[test]
fn postgres__deallocate__without_prepare__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DEALLOCATE my_query",
    r#"(ErrorNode
  (Identifier "DEALLOCATE")
  (Whitespace " ")
  (Identifier "my_query"))"#
  );
}
