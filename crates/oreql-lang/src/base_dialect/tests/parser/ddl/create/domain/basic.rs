use super::*;

/// Basic CREATE DOMAIN with type (SQL standard T191)
#[test]
fn base__create_domain__basic__should_parse() {
  assert_tree!(
    "CREATE DOMAIN my_type AS INT",
    r#"(CreateDomainStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "my_type")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT")))"#
  );
}

/// CREATE DOMAIN with NOT NULL constraint
#[test]
fn base__create_domain__not_null__should_parse() {
  assert_tree!(
    "CREATE DOMAIN positive_int AS INT NOT NULL",
    r#"(CreateDomainStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "positive_int")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
  );
}

/// CREATE DOMAIN with CHECK constraint
#[test]
fn base__create_domain__check_constraint__should_parse() {
  assert_tree!(
    "CREATE DOMAIN rating AS INT CHECK (VALUE BETWEEN 1 AND 10)",
    r#"(CreateDomainStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "rating")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BetweenExpression
      (KeywordValue "VALUE")
      (Whitespace " ")
      (KeywordBetween "BETWEEN")
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Whitespace " ")
      (KeywordAnd "AND")
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))
    (RParen ")")))"#
  );
}

/// CREATE DOMAIN with DEFAULT value
#[test]
fn base__create_domain__default_value__should_parse() {
  assert_tree!(
    "CREATE DOMAIN status AS TEXT DEFAULT 'active'",
    r#"(CreateDomainStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDomain "DOMAIN")
  (Whitespace " ")
  (Identifier "status")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordText "TEXT"))
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (StringLiteral
    (Whitespace " ")
    (String "'active'")))"#
  );
}
