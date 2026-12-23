use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

/// [Dispatch handler] Parse MySQL `DEFINER [=] {'user'@'host' | CURRENT_USER}`
pub fn parse_create_view_definer_modifier(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordDefiner));
  context.eat_next_significant_token::<MysqlDialect>(); // DEFINER
  context.eat_if::<MysqlDialect>(OreqlSyntaxKind::Eq);
  if context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::KeywordCurrentUser) {
    context.eat_next_significant_token::<MysqlDialect>();
    if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::LParen) {
      context.expect::<MysqlDialect>(
        OreqlSyntaxKind::RParen,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }
  } else {
    MysqlDialect::parse_expression(context);
    if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::At) {
      MysqlDialect::parse_expression(context);
    }
  }
}
