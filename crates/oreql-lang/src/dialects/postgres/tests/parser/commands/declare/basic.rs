use super::*;

/// OPEN cursor_name - ISO SQL F431 cursor management
#[test]
fn postgres__cursor__open__should_parse() {
  assert_tree!(
    PostgresDialect,
    "OPEN my_cursor",
    r#"(ErrorNode
  (Identifier "OPEN")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

#[test]
fn postgres__declare__with_variable__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE x INT DEFAULT 10",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "x")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}

/// DECLARE name CONDITION FOR SQLSTATE 'value' - ISO SQL PSM condition declaration
#[test]
fn postgres__declare__condition_for_sqlstate__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE my_error CONDITION FOR SQLSTATE '45000'",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "SQLSTATE")
  (Whitespace " ")
  (String "'45000'"))"#
  );
}

/// DECLARE name CONDITION FOR numeric code: named condition with numeric code
#[test]
fn postgres__declare__condition_for_numeric__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE not_found CONDITION FOR 1329",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Number "1329"))"#
  );
}

/// DECLARE name SCROLL CURSOR FOR query - ISO SQL F431 scrollable cursor
#[test]
fn postgres__declare__cursor_scroll__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE cur SCROLL CURSOR FOR SELECT 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "cur")
  (Whitespace " ")
  (KeywordScroll "SCROLL")
  (Whitespace " ")
  (KeywordCursor "CURSOR")
  (Whitespace " ")
  (KeywordFor "FOR")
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

/// DECLARE name SENSITIVE SCROLL CURSOR FOR query - ISO SQL F431 sensitive scrollable cursor
#[test]
fn postgres__declare__cursor_sensitive_scroll__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DECLARE cur SENSITIVE SCROLL CURSOR FOR SELECT 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "cur")
  (Whitespace " ")
  (KeywordSensitive "SENSITIVE")
  (Whitespace " ")
  (KeywordScroll "SCROLL")
  (Whitespace " ")
  (KeywordCursor "CURSOR")
  (Whitespace " ")
  (KeywordFor "FOR")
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
