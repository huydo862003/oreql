use super::*;

#[test]
fn base__select__keyword_plan_as_column__should_parse() {
  assert_tree!(
    "SELECT plan FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordPlan "plan")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn base__select__keyword_query_as_alias__should_parse() {
  assert_tree!(
    "SELECT 1 AS query",
    r#"(SelectStatement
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
        (KeywordQuery "query")))))"#
  );
}

#[test]
fn base__select__keyword_each_as_table_alias__should_parse() {
  assert_tree!(
    "SELECT each.id FROM t each",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (KeywordEach "each")
        (Dot ".")
        (Identifier "id"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordEach "each")))))"#
  );
}

#[test]
fn base__select__keyword_wait_others_placing_program_as_columns__should_parse() {
  assert_tree!(
    "SELECT wait, others, placing, program FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordWait "wait")
      (Comma ",")
      (Whitespace " ")
      (KeywordOthers "others")
      (Comma ",")
      (Whitespace " ")
      (KeywordPlacing "placing")
      (Comma ",")
      (Whitespace " ")
      (KeywordProgram "program")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
