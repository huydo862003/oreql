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
