use super::*;

#[test]
fn tsql__try_catch__begin__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BEGIN TRY SELECT 1 END TRY BEGIN CATCH SELECT 0 END CATCH",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTry "TRY")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordTry "TRY")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordCatch "CATCH")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))))
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordCatch "CATCH"))"#
  );
}
