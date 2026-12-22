use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE [OR REPLACE] [EDITIONABLE|NONEDITIONABLE] FUNCTION name [(params)] RETURN type [DETERMINISTIC] [AUTHID {DEFINER|CURRENT_USER}] AS|IS BEGIN ... END`
#[inline]
pub fn parse_oracle_create_function(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CREATE
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordOr) {
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordReplace);
  }
  // Optional EDITIONABLE / NONEDITIONABLE modifier
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordEditionable);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordNoneditionable);
  context.eat_next_significant_token::<OracleDialect>(); // FUNCTION
  OracleDialect::parse_name_reference(context);
  // Optional parameter list
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen) {
    if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::RParen) {
      loop {
        context.builder.start_node();
        OracleDialect::parse_identifier(context);
        // Optional IN / OUT / IN OUT direction
        if matches!(
          context.next_significant_kind::<OracleDialect>(),
          OreqlSyntaxKind::KeywordIn | OreqlSyntaxKind::KeywordOut | OreqlSyntaxKind::KeywordInout
        ) {
          context.eat_next_significant_token::<OracleDialect>();
        }
        OracleDialect::parse_data_type(context);
        context
          .builder
          .finish_node(OreqlSyntaxKind::ColumnDefinition);
        if !context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::RParen);
  }
  // RETURN type (Oracle uses RETURN, not RETURNS)
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordReturn) {
    OracleDialect::parse_data_type(context);
  }
  // Optional DETERMINISTIC / PIPELINED / PARALLEL_ENABLE: appear as identifiers
  while context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    context.eat_next_significant_token::<OracleDialect>();
  }
  // Optional AUTHID {DEFINER|CURRENT_USER}
  // AUTHID is not a keyword so appears as Identifier; CURRENT_USER is a keyword
  // After DETERMINISTIC/etc, an Identifier here is AUTHID followed by its value
  // We already consumed pure-Identifier tokens above; check for CURRENT_USER value
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordCurrentUser);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordAs);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordIs);
  // External language binding: LANGUAGE C LIBRARY lib NAME 'func' (no BEGIN block)
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordLanguage) {
    context.eat_next_significant_token::<OracleDialect>(); // LANGUAGE
    while !matches!(
      context.next_significant_kind::<OracleDialect>(),
      OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::Eof
    ) {
      context.eat_next_significant_token::<OracleDialect>();
    }
  } else if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordBegin) {
    context.builder.start_node();
    context.eat_next_significant_token::<OracleDialect>(); // BEGIN
    if context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordNull) {
      context.eat_if::<OracleDialect>(OreqlSyntaxKind::Semicolon);
    } else {
      while !matches!(
        context.next_significant_kind::<OracleDialect>(),
        OreqlSyntaxKind::KeywordEnd | OreqlSyntaxKind::Eof
      ) {
        OracleDialect::parse_statement(context);
        context.eat_if::<OracleDialect>(OreqlSyntaxKind::Semicolon);
      }
    }
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordEnd);
    context.builder.finish_node(OreqlSyntaxKind::BeginStatement);
  }
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::Semicolon);
  context
    .builder
    .finish_node(OreqlSyntaxKind::CreateFunctionStatement);
}
