use super::*;

#[test]
fn hive__alter_table__set_serde__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET SERDE 'org.apache.hadoop.hive.serde2.lazy.LazySimpleSerDe'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (SetSerdeClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSerde "SERDE")
    (StringLiteral
      (Whitespace " ")
      (String "'org.apache.hadoop.hive.serde2.lazy.LazySimpleSerDe'"))))"#
  );
}

#[test]
fn hive__alter_table__set_serde_with_serdeproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET SERDE 'org.example.Serde' WITH SERDEPROPERTIES ('key'='value')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (SetSerdeClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSerde "SERDE")
    (StringLiteral
      (Whitespace " ")
      (String "'org.example.Serde'"))
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordSerdeproperties "SERDEPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'key'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'value'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__alter_table__set_serdeproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET SERDEPROPERTIES ('key'='value')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetSerdepropertiesClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSerdeproperties "SERDEPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'key'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'value'")))
      (RParen ")"))))"#
  );
}

// SET SERDE covers unique serdeproperties-only variant
#[test]
fn hive__alter_table__set_serdeproperties_only__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t SET SERDEPROPERTIES ('field.delim'=',')"#,
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetSerdepropertiesClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSerdeproperties "SERDEPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'field.delim'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "','")))
      (RParen ")"))))"#
  );
}
