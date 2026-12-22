use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE [OR REPLACE] [PUBLIC] SYNONYM name FOR target`
#[inline]
pub fn parse_oracle_create_synonym(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CREATE
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordOr) {
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordReplace);
  }
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordPublic);
  context.eat_next_significant_token::<OracleDialect>(); // SYNONYM
  OracleDialect::parse_name_reference(context);
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::KeywordFor,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "FOR" },
  );
  OracleDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateSynonymStatement);
}
