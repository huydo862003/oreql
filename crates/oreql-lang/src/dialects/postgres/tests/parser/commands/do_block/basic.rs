use super::*;

#[test]
fn postgres__do_block__anonymous_plpgsql__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DO $$ BEGIN RAISE NOTICE 'hello'; END $$",
    r#"(DoStatement
  (KeywordDo "DO")
  (Whitespace " ")
  (HeredocString "$$ BEGIN RAISE NOTICE 'hello'; END $$"))"#
  );
}

#[test]
fn postgres__do_block__with_language__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DO LANGUAGE plpgsql $$ BEGIN NULL; END $$",
    r#"(DoStatement
  (KeywordDo "DO")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql")
  (Whitespace " ")
  (HeredocString "$$ BEGIN NULL; END $$"))"#
  );
}

#[test]
fn postgres__do_block__language_sql__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DO $$ SELECT 1 $$ LANGUAGE SQL",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL"))"#
  );
}
