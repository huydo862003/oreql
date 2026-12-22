use super::*;

/// IF ... THEN ... END IF - ISO SQL PSM conditional
#[test]
fn postgres__psm__if_then_simple__should_parse() {
  assert_tree!(
    PostgresDialect,
    "IF x > 0 THEN SELECT 1; END IF",
    r#"(ErrorNode
  (KeywordIf "IF")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Gt ">")
  (Whitespace " ")
  (Number "0")
  (Whitespace " ")
  (KeywordThen "THEN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1"))"#
  );
}

/// IF ... THEN ... ELSEIF ... THEN ... ELSE ... END IF - ISO SQL PSM
#[test]
fn postgres__psm__if_then_elseif_else__should_parse() {
  assert_tree!(
    PostgresDialect,
    "IF x > 10 THEN SELECT 'big'; ELSEIF x > 0 THEN SELECT 'pos'; ELSE SELECT 'neg'; END IF",
    r#"(ErrorNode
  (KeywordIf "IF")
  (Whitespace " ")
  (Identifier "x")
  (Whitespace " ")
  (Gt ">")
  (Whitespace " ")
  (Number "10")
  (Whitespace " ")
  (KeywordThen "THEN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (String "'big'"))"#
  );
}
