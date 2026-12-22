use super::*;

/// BigQuery `@@error.message` / `@@error.statement_text` system error variables
#[test]
fn bigquery__expr__error_message__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT @@error.message",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (UnaryExpression
        (Operator
          (Whitespace " ")
          (DAt "@@"))
        (DotExpression
          (KeywordError "error")
          (Dot ".")
          (Identifier "message"))))))"#
  );
}

/// BigQuery labeled loops `loop_label: LOOP ... BREAK loop_label; END LOOP loop_label`
#[test]
fn bigquery__labeled_loop__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "BEGIN my_loop: LOOP SELECT 1; BREAK my_loop; END LOOP my_loop; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (LabeledStatement
    (Whitespace " ")
    (Identifier "my_loop")
    (Colon ":")
    (LoopStatement
      (Whitespace " ")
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
      (LeaveStatement
        (Whitespace " ")
        (KeywordLeave "BREAK")
        (Whitespace " ")
        (Identifier "my_loop"))
      (Semicolon ";")
      (Whitespace " ")
      (KeywordEnd "END")
      (Whitespace " ")
      (KeywordLoop "LOOP"))
    (Whitespace " ")
    (Identifier "my_loop"))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// BigQuery `WITH(variable AS expr, result_expr)` inline local variable binding within expression
#[test]
fn bigquery__expr__with_inline_var__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT WITH(x AS 1, x + 1)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordWith "WITH")
        (LParen "(")
        (AliasExpression
          (Identifier "x")
          (Whitespace " ")
          (KeywordAs "AS")
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))
        (Comma ",")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "x")
          (Operator
            (Whitespace " ")
            (Plus "+"))
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))
        (RParen ")")))))"#
  );
}

/// BigQuery `RANGE<DATE>` range type with angle-bracket type parameter
#[test]
fn bigquery__range_date_type__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT RANGE<DATE> '[2024-01-01, 2024-12-31)'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (RangeLiteral
        (Whitespace " ")
        (KeywordRange "RANGE")
        (Lt "<")
        (DataType
          (KeywordDate "DATE"))
        (Gt ">")
        (StringLiteral
          (Whitespace " ")
          (String "'[2024-01-01, 2024-12-31)'"))))))"#
  );
}

/// BigQuery `REPEAT ... UNTIL cond END REPEAT` procedural loop
#[test]
fn bigquery__repeat_until__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "BEGIN REPEAT SET x = 1; UNTIL x >= 10 END REPEAT; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (RepeatStatement
    (Whitespace " ")
    (KeywordRepeat "REPEAT")
    (SetStatement
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (Identifier "x")
      (Whitespace " ")
      (Eq "=")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Semicolon ";")
    (Whitespace " ")
    (KeywordUntil "UNTIL")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gte ">="))
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))
    (Whitespace " ")
    (KeywordEnd "END")
    (Whitespace " ")
    (KeywordRepeat "REPEAT"))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// BigQuery `FOR row IN (SELECT ...) DO ... END FOR` procedural for-loop
#[test]
fn bigquery__for_in_do__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "BEGIN FOR row IN (SELECT 1 AS id) DO SELECT row.id; END FOR; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (ForStatement
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordRow "row")
    (Whitespace " ")
    (KeywordIn "IN")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (AliasExpression
              (NumberLiteral
                (Whitespace " ")
                (Number "1"))
              (Whitespace " ")
              (KeywordAs "AS")
              (Whitespace " ")
              (Identifier "id")))))
      (RParen ")"))
    (Whitespace " ")
    (KeywordDo "DO")
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (DotExpression
            (RowExpression
              (Whitespace " ")
              (KeywordRow "row"))
            (Dot ".")
            (Identifier "id")))))
    (Semicolon ";")
    (Whitespace " ")
    (KeywordEnd "END")
    (Whitespace " ")
    (KeywordFor "FOR"))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// BigQuery `EXECUTE IMMEDIATE sql` dynamic SQL execution
#[test]
fn bigquery__execute_immediate__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "BEGIN EXECUTE IMMEDIATE 'SELECT 1'; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (ExecuteImmediateStatement
    (Whitespace " ")
    (KeywordExecute "EXECUTE")
    (Whitespace " ")
    (KeywordImmediate "IMMEDIATE")
    (StringLiteral
      (Whitespace " ")
      (String "'SELECT 1'")))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// BigQuery `RAISE USING MESSAGE = ...` / `RAISE` exception re-raise
#[test]
fn bigquery__raise_message__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "BEGIN RAISE USING MESSAGE = 'error'; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (RaiseStatement
    (Whitespace " ")
    (KeywordRaise "RAISE")
    (Whitespace " ")
    (KeywordUsing "USING")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "MESSAGE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'error'"))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// BigQuery `BREAK [label]` / `CONTINUE [label]` / `LEAVE [label]` / `ITERATE [label]` loop control
#[test]
fn bigquery__break_loop__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "BEGIN LOOP BREAK; END LOOP; END",
    r#"(CompoundStatement
  (KeywordBegin "BEGIN")
  (LoopStatement
    (Whitespace " ")
    (KeywordLoop "LOOP")
    (LeaveStatement
      (Whitespace " ")
      (KeywordLeave "BREAK"))
    (Semicolon ";")
    (Whitespace " ")
    (KeywordEnd "END")
    (Whitespace " ")
    (KeywordLoop "LOOP"))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
