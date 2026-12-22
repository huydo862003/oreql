use super::*;

#[test]
fn hive__describe__extended__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE EXTENDED t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordExtended "EXTENDED")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__describe__table__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__describe__desc_shorthand__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESC t",
    r#"(DescribeStatement
  (KeywordDesc "DESC")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__describe__formatted__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE FORMATTED t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordFormatted "FORMATTED")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__describe__database__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE DATABASE mydb",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn hive__describe__function__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE FUNCTION myudf",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "myudf"))"#
  );
}

#[test]
fn hive__describe__function_extended__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE FUNCTION EXTENDED myudf",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (KeywordExtended "EXTENDED")
  (Whitespace " ")
  (Identifier "myudf"))"#
  );
}

#[test]
fn hive__describe__table_column__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE t col_name",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (Identifier "col_name"))"#
  );
}

#[test]
fn hive__describe__formatted_table_column__should_parse() {
  assert_tree!(
    HiveDialect,
    "DESCRIBE FORMATTED t col_name",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordFormatted "FORMATTED")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (Identifier "col_name"))"#
  );
}
