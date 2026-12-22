use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::MysqlDialect;

/// [Dispatch handler] Parse MySQL `CREATE INDEX` keyword-eq-identifier option (`ALGORITHM = INPLACE`, `LOCK = NONE`)
pub fn parse_create_index_kv_option(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<MysqlDialect>(); // ALGORITHM | LOCK
  context.eat_if::<MysqlDialect>(OreqlSyntaxKind::Eq);
  MysqlDialect::parse_identifier(context);
}

/// [Dispatch handler] Parse MySQL `{USE | FORCE | IGNORE} {INDEX | KEY} [FOR {JOIN | ORDER BY | GROUP BY}] (idx, ...)`
pub fn parse_index_hint_clause(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<MysqlDialect>(); // USE | FORCE | IGNORE
  context.eat_next_significant_token::<MysqlDialect>(); // INDEX | KEY
  if context.eat_if::<MysqlDialect>(OreqlSyntaxKind::KeywordFor)
    && matches!(
      context.next_significant_kind::<MysqlDialect>(),
      OreqlSyntaxKind::KeywordJoin
        | OreqlSyntaxKind::KeywordOrderBy
        | OreqlSyntaxKind::KeywordGroupBy
    )
  {
    context.eat_next_significant_token::<MysqlDialect>();
  }
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  if !context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::RParen) {
    loop {
      MysqlDialect::parse_identifier(context);
      if !context.eat_if::<MysqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::IndexHintExpression);
}
