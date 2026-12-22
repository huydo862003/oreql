use super::*;

#[test]
fn base__alter_sequence__minvalue__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq MINVALUE 1",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceMinvalueClause
    (Whitespace " ")
    (KeywordMinvalue "MINVALUE")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

#[test]
fn base__alter_sequence__no_minvalue__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq NO MINVALUE",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceNoMinvalueClause
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordMinvalue "MINVALUE")))"#
  );
}

#[test]
fn base__alter_sequence__maxvalue__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq MAXVALUE 1000",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceMaxvalueClause
    (Whitespace " ")
    (KeywordMaxvalue "MAXVALUE")
    (NumberLiteral
      (Whitespace " ")
      (Number "1000"))))"#
  );
}

#[test]
fn base__alter_sequence__no_maxvalue__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq NO MAXVALUE",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceNoMaxvalueClause
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordMaxvalue "MAXVALUE")))"#
  );
}

#[test]
fn base__alter_sequence__cycle__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq CYCLE",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (Whitespace " ")
  (KeywordCycle "CYCLE"))"#
  );
}

#[test]
fn base__alter_sequence__no_cycle__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq NO CYCLE",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceNoCycleClause
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordCycle "CYCLE")))"#
  );
}

#[test]
fn base__alter_sequence__cache__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq CACHE 10",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceCacheClause
    (Whitespace " ")
    (KeywordCache "CACHE")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

#[test]
fn base__alter_sequence__start__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq START WITH 100",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceStartWithClause
    (Whitespace " ")
    (KeywordStartWith "START WITH")
    (NumberLiteral
      (Whitespace " ")
      (Number "100"))))"#
  );
}

#[test]
fn base__alter_sequence__set_schema__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq SET SCHEMA newschema",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}

#[test]
fn base__alter_sequence__owner_to__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq OWNER TO alice",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}

#[test]
fn base__alter_sequence__increment_by__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq INCREMENT BY 10",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceIncrementByClause
    (Whitespace " ")
    (KeywordIncrement "INCREMENT")
    (Whitespace " ")
    (KeywordBy "BY")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

#[test]
fn base__alter_sequence__restart_with__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq RESTART WITH 1",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceRestartClause
    (Whitespace " ")
    (KeywordRestart "RESTART")
    (Whitespace " ")
    (KeywordWith "WITH")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

#[test]
fn base__alter_sequence__owned_by__should_parse() {
  assert_tree!(
    "ALTER SEQUENCE myseq OWNED BY t.id",
    r#"(AlterSequenceStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "myseq")
  (AlterSequenceOwnedByClause
    (Whitespace " ")
    (KeywordOwned "OWNED")
    (Whitespace " ")
    (KeywordBy "BY")
    (DotExpression
      (Whitespace " ")
      (Identifier "t")
      (Dot ".")
      (Identifier "id"))))"#
  );
}
