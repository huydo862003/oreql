use super::*;

#[test]
fn redshift__transaction__begin__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}

#[test]
fn redshift__transaction__begin_transaction__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "BEGIN TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn redshift__transaction__begin_work__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "BEGIN WORK",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}

#[test]
fn redshift__transaction__start__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "START TRANSACTION",
    r#"(BeginStatement
  (KeywordStart "START")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
