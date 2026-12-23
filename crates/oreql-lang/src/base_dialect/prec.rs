//! Operator precedence levels shared across all dialects
//!
//! These constants must stay in sync with the `infix_operators` table in `DialectParserConfig`
//! Use `PREC_<GROUP> + 1` as `min_binding_power` to stop parsing before that group

/// Assignment (`:=`)
pub const ASSIGN: u8 = 10;
/// Logical OR
pub const OR: u8 = 20;
/// Logical AND
pub const AND: u8 = 30;
/// Equality (`=`, `!=`, `<=>`)
pub const EQ: u8 = 40;
/// Predicates: `IN`, `NOT IN`, `BETWEEN`, `LIKE`, `IS`, `SIMILAR TO`, etc
pub const PREDICATE: u8 = 50;
/// Comparison (`<`, `<=`, `>`, `>=`)
pub const CMP: u8 = 60;
/// Bitwise (`&`, `|`, `^`)
pub const BITWISE: u8 = 70;
/// Additive (`+`, `-`, `MOD`, `||`)
pub const ADD: u8 = 80;
/// Multiplicative (`*`, `/`, `DIV`)
pub const MUL: u8 = 90;
/// Postfix qualifiers: `FORMAT`, `FILTER`, `OVER`, `WITHIN GROUP`
pub const POSTFIX: u8 = 110;
/// Type cast (`::`, `.:`)
pub const TYPE_CAST: u8 = 120;
/// Member access (`.`)
pub const DOT: u8 = 130;
