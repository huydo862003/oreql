use super::*;

#[test]
fn hive__create_view__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE VIEW v AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (  (Identifier "v"
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (      (Identifier "id")
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (        (Identifier "t"))))"#
  );
}

#[test]
fn hive__create_view__or_replace__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE OR REPLACE VIEW v AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (  (Identifier "v"
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
