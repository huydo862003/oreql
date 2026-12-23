use super::*;

/// WHILE ... DO ... END WHILE - ISO SQL PSM loop
#[test]
fn base__psm__while_do__should_parse() {
  assert_tree!(
    "WHILE x > 0 DO SELECT x; END WHILE",
    r#"(WhileStatement
  (KeywordWhile "WHILE")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Whitespace " ")
  (KeywordDo "DO")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "x"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordWhile "WHILE"))"#
  );
}

/// LOOP ... END LOOP - ISO SQL PSM unconditional loop
#[test]
fn base__psm__loop__should_parse() {
  assert_tree!(
    "LOOP SELECT 1; END LOOP",
    r#"(LoopStatement
  (KeywordLoop "LOOP")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordLoop "LOOP"))"#
  );
}

/// REPEAT ... UNTIL ... END REPEAT - ISO SQL PSM post-test loop
#[test]
fn base__psm__repeat_until__should_parse() {
  assert_tree!(
    "REPEAT SELECT 1; UNTIL x > 10 END REPEAT",
    r#"(RepeatStatement
  (KeywordRepeat "REPEAT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordUntil "UNTIL")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordRepeat "REPEAT"))"#
  );
}

/// ITERATE label - ISO SQL PSM loop control
#[test]
fn base__psm__iterate__should_parse() {
  assert_tree!(
    "ITERATE my_loop",
    r#"(IterateStatement
  (KeywordIterate "ITERATE")
  (Whitespace " ")
  (Identifier "my_loop"))"#
  );
}

/// LEAVE label - ISO SQL PSM loop exit
#[test]
fn base__psm__leave__should_parse() {
  assert_tree!(
    "LEAVE my_loop",
    r#"(LeaveStatement
  (KeywordLeave "LEAVE")
  (Whitespace " ")
  (Identifier "my_loop"))"#
  );
}

/// FOR ... AS SELECT ... DO ... END FOR - ISO SQL PSM cursor for-loop
#[test]
fn base__psm__for_as_select_do__should_parse() {
  assert_tree!(
    "FOR emp AS SELECT name FROM employees DO SELECT emp; END FOR",
    r#"(ForStatement
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "emp")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "name")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "employees"))))
  (Whitespace " ")
  (KeywordDo "DO")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "emp"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordFor "FOR"))"#
  );
}

/// FOR ... AS cursor CURSOR FOR select DO ... END FOR - ISO SQL PSM named cursor form
#[test]
fn base__psm__for_named_cursor_do__should_parse() {
  assert_tree!(
    "FOR emp AS cur CURSOR FOR SELECT id FROM t DO SELECT emp; END FOR",
    r#"(ForStatement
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
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordDo "DO")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "emp"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordFor "FOR"))"#
  );
}
