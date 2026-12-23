use super::*;

/// DEALLOCATE PREPARE name - ISO SQL dynamic SQL
#[test]
fn base__deallocate__with_prepare__should_parse() {
  assert_tree!(
    "DEALLOCATE PREPARE stmt",
    r#"(DeallocateStatement
  (KeywordDeallocate "DEALLOCATE")
  (Whitespace " ")
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt"))"#
  );
}

/// DEALLOCATE name - without PREPARE keyword
#[test]
fn base__deallocate__without_prepare__should_parse() {
  assert_tree!(
    "DEALLOCATE my_query",
    r#"(DeallocateStatement
  (KeywordDeallocate "DEALLOCATE")
  (Whitespace " ")
  (Identifier "my_query"))"#
  );
}
