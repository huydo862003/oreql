use super::*;

/// CREATE CAST with WITH FUNCTION - ISO SQL user-defined cast
#[test]
fn base__create_cast__with_function__should_parse() {
  assert_tree!(
    "CREATE CAST (INTEGER AS TEXT) WITH FUNCTION my_func",
    r#"(CreateCastStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordCast "CAST")
  (Whitespace " ")
  (LParen "(")
  (CastTypeSignature
    (DataType
      (KeywordInteger "INTEGER"))
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "my_func"))"#
  );
}

/// CREATE CAST WITHOUT FUNCTION - identity or binary-compatible cast
#[test]
fn base__create_cast__without_function__should_parse() {
  assert_tree!(
    "CREATE CAST (INTEGER AS TEXT) WITHOUT FUNCTION",
    r#"(CreateCastStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordCast "CAST")
  (Whitespace " ")
  (LParen "(")
  (CastTypeSignature
    (DataType
      (KeywordInteger "INTEGER"))
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordWithout "WITHOUT")
  (Whitespace " ")
  (KeywordFunction "FUNCTION"))"#
  );
}

/// DROP CAST with CASCADE - ISO SQL cast removal
#[test]
fn base__drop_cast__cascade__should_parse() {
  assert_tree!(
    "DROP CAST (INTEGER AS TEXT) CASCADE",
    r#"(DropCastStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordCast "CAST")
  (Whitespace " ")
  (LParen "(")
  (CastTypeSignature
    (DataType
      (KeywordInteger "INTEGER"))
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

/// DROP CAST with RESTRICT
#[test]
fn base__drop_cast__restrict__should_parse() {
  assert_tree!(
    "DROP CAST (INTEGER AS TEXT) RESTRICT",
    r#"(DropCastStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordCast "CAST")
  (Whitespace " ")
  (LParen "(")
  (CastTypeSignature
    (DataType
      (KeywordInteger "INTEGER"))
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (RParen ")")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}
