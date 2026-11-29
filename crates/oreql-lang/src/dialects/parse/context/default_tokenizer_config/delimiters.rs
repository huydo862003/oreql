oreql_macros::dialect_config! {
  /// Directive keyword(s) that dynamically change the statement delimiter
  /// (e.g. `Some(&["DELIMITER"])` in MySQL or `Some(&["SET", "SQLTERMINATOR"])` in Oracle), or `None` if unsupported
  pub struct DynamicDelimiterDirectiveConfig(Option<&'static [&'static str]>) = None;
}
