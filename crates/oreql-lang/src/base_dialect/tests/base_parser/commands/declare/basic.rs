use super::*;

/// OPEN cursor_name - ISO SQL F431 cursor management
#[test]
fn base__cursor__open__should_parse() {
  assert_tree!(
    "OPEN my_cursor",
    r#"(OpenStatement
  (KeywordOpen "OPEN")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

/// CLOSE cursor_name - ISO SQL F431 cursor management
#[test]
fn base__cursor__close__should_parse() {
  assert_tree!(
    "CLOSE my_cursor",
    r#"(CloseStatement
  (KeywordClose "CLOSE")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

#[test]
fn base__declare__with_variable__should_parse() {
  assert_tree!(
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
fn base__declare__condition_for_sqlstate__should_parse() {
  assert_tree!(
    "DECLARE my_error CONDITION FOR SQLSTATE '45000'",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "my_error")
  (Whitespace " ")
  (KeywordCondition "CONDITION")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "SQLSTATE")
  (Whitespace " ")
  (String "'45000'"))"#
  );
}

/// DECLARE name CONDITION FOR numeric code - named condition with numeric code
#[test]
fn base__declare__condition_for_numeric__should_parse() {
  assert_tree!(
    "DECLARE not_found CONDITION FOR 1329",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "not_found")
  (Whitespace " ")
  (KeywordCondition "CONDITION")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Number "1329"))"#
  );
}

/// DECLARE name INSENSITIVE CURSOR FOR query - ISO SQL F431 cursor sensitivity
#[test]
fn base__declare__cursor_insensitive__should_parse() {
  assert_tree!(
    "DECLARE cur INSENSITIVE CURSOR FOR SELECT 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "cur")
  (Whitespace " ")
  (KeywordInsensitive "INSENSITIVE")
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

/// DECLARE name SCROLL CURSOR FOR query - ISO SQL F431 scrollable cursor
#[test]
fn base__declare__cursor_scroll__should_parse() {
  assert_tree!(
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

/// DECLARE name NO SCROLL CURSOR FOR query - ISO SQL F431 non-scrollable cursor
#[test]
fn base__declare__cursor_no_scroll__should_parse() {
  assert_tree!(
    "DECLARE cur NO SCROLL CURSOR FOR SELECT 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "cur")
  (Whitespace " ")
  (KeywordNo "NO")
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
fn base__declare__cursor_sensitive_scroll__should_parse() {
  assert_tree!(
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

#[test]
fn base__declare__with_cursor__should_parse() {
  assert_tree!(
    "DECLARE cur CURSOR FOR SELECT 1",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "cur")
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
