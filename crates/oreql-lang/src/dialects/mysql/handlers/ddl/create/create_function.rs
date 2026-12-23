use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

/// [Dispatch handler] Parse MySQL `SQL SECURITY DEFINER | INVOKER` function characteristic
pub fn parse_mysql_sql_security(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordSqlSecurity)
  );
  context.eat_next_significant_token::<MysqlDialect>(); // SQL SECURITY
  MysqlDialect::parse_identifier(context); // DEFINER | INVOKER
}

/// [Dispatch handler] Parse MySQL `RETURN expr` single-expression function body
pub fn parse_mysql_function_return(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordReturn));
  context.eat_next_significant_token::<MysqlDialect>(); // RETURN
  MysqlDialect::parse_expression(context);
}
