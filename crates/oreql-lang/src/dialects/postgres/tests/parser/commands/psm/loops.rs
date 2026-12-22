use super::*;

/// WHILE ... DO ... END WHILE - ISO SQL PSM loop
#[test]
fn postgres__psm__while_do__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WHILE x > 0 DO SELECT x; END WHILE",
    r#"(ErrorNode
  (Identifier "WHILE")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Gt ">")
  (Whitespace " ")
  (Number "0")
  (Whitespace " ")
  (KeywordDo "DO")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "x"))"#
  );
}

/// ITERATE label - ISO SQL PSM loop control
#[test]
fn postgres__psm__iterate__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ITERATE my_loop",
    r#"(ErrorNode
  (Identifier "ITERATE")
  (Whitespace " ")
  (Identifier "my_loop"))"#
  );
}

/// FOR ... AS SELECT ... DO ... END FOR - ISO SQL PSM cursor for-loop
#[test]
fn postgres__psm__for_as_select_do__should_parse() {
  assert_tree!(
    PostgresDialect,
    "FOR emp AS SELECT name FROM employees DO SELECT emp; END FOR",
    r#"(ErrorNode
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "emp")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "name")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "employees")
  (Whitespace " ")
  (KeywordDo "DO")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "emp"))"#
  );
}

/// FOR ... AS cursor CURSOR FOR select DO ... END FOR - ISO SQL PSM named cursor form
#[test]
fn postgres__psm__for_named_cursor_do__should_parse() {
  assert_tree!(
    PostgresDialect,
    "FOR emp AS cur CURSOR FOR SELECT id FROM t DO SELECT emp; END FOR",
    r#"(ErrorNode
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "emp")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "cur")
  (Whitespace " ")
  (KeywordCursor "CURSOR")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "id")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordDo "DO")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "emp"))"#
  );
}
