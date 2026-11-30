// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

//! A PostgreSQL server's error as `pdo_pgsql` gives it: the text libpq writes from the error's
//! fields (its severity and message, the `LINE` of the statement where the server's position
//! falls with a caret under it, then `DETAIL`, `HINT` and `CONTEXT`), and the text PDO gives
//! each SQLSTATE.

use sqlx::postgres::{PgDatabaseError, PgErrorPosition, PgSeverity};

/// The widest a `LINE` shows of its line, and how near its end the caret may stand before the
/// line's start is cut.
const SHOWN: usize = 60;
const RIGHT: usize = 10;

/// The text PDO gives each SQLSTATE a PostgreSQL server can send, as PHP gives it: every code of
/// PostgreSQL's own list and a few of no list, read one by one.
const CLASS_TEXTS: &[(&str, &str)] = &[
    ("03000", "Sql statement not yet complete"),
    ("08000", "Connection exception"),
    ("08001", "Client unable to establish connection"),
    ("08003", "Connection does not exist"),
    ("08004", "Server rejected the connection"),
    ("08006", "Connection failure"),
    ("08007", "Connection failure during transaction"),
    ("08P01", "<<Unknown error>>"),
    ("09000", "Triggered action exception"),
    ("0A000", "Feature not supported"),
    ("0B000", "Invalid transaction initiation"),
    ("0F000", "Locator exception"),
    ("0F001", "Invalid locator specification"),
    ("0L000", "Invalid grantor"),
    ("0LP01", "Invalid grant operation"),
    ("0P000", "Invalid role specification"),
    ("0Z000", "<<Unknown error>>"),
    ("0Z002", "<<Unknown error>>"),
    ("10608", "<<Unknown error>>"),
    ("20000", "<<Unknown error>>"),
    ("21000", "Cardinality violation"),
    ("22000", "Data exception"),
    ("22001", "String data, right truncated"),
    ("22002", "Indicator variable required but not supplied"),
    ("22003", "Numeric value out of range"),
    ("22004", "Null value not allowed"),
    ("22005", "Error in assignment"),
    ("22007", "Invalid datetime format"),
    ("22008", "Datetime field overflow"),
    ("22009", "Invalid time zone displacement value"),
    ("2200B", "Escape character conflict"),
    ("2200C", "Invalid use of escape character"),
    ("2200D", "Invalid escape octet"),
    ("2200F", "Zero length character string"),
    ("2200G", "Most specific type mismatch"),
    ("2200H", "<<Unknown error>>"),
    ("2200L", "<<Unknown error>>"),
    ("2200M", "<<Unknown error>>"),
    ("2200N", "<<Unknown error>>"),
    ("2200S", "<<Unknown error>>"),
    ("2200T", "<<Unknown error>>"),
    ("22010", "Invalid indicator parameter value"),
    ("22011", "Substring error"),
    ("22012", "Division by zero"),
    ("22013", "<<Unknown error>>"),
    ("22014", "<<Unknown error>>"),
    ("22015", "Interval field overflow"),
    ("22016", "<<Unknown error>>"),
    ("22018", "Invalid character value for cast specification"),
    ("22019", "Invalid escape character"),
    ("2201B", "Invalid regular expression"),
    ("2201E", "Invalid argument for logarithm"),
    ("2201F", "Invalid argument for power function"),
    ("2201G", "Invalid argument for width bucket function"),
    ("2201W", "<<Unknown error>>"),
    ("2201X", "<<Unknown error>>"),
    ("22021", "Character not in repertoire"),
    ("22022", "Indicator overflow"),
    ("22023", "Invalid parameter value"),
    ("22024", "Unterminated c string"),
    ("22025", "Invalid escape sequence"),
    ("22026", "String data, length mismatch"),
    ("22027", "Trim error"),
    ("2202E", "Array subscript error"),
    ("2202G", "<<Unknown error>>"),
    ("2202H", "<<Unknown error>>"),
    ("22030", "<<Unknown error>>"),
    ("22031", "<<Unknown error>>"),
    ("22032", "<<Unknown error>>"),
    ("22033", "<<Unknown error>>"),
    ("22034", "<<Unknown error>>"),
    ("22035", "<<Unknown error>>"),
    ("22036", "<<Unknown error>>"),
    ("22037", "<<Unknown error>>"),
    ("22038", "<<Unknown error>>"),
    ("22039", "<<Unknown error>>"),
    ("2203A", "<<Unknown error>>"),
    ("2203B", "<<Unknown error>>"),
    ("2203C", "<<Unknown error>>"),
    ("2203D", "<<Unknown error>>"),
    ("2203E", "<<Unknown error>>"),
    ("2203F", "<<Unknown error>>"),
    ("2203G", "<<Unknown error>>"),
    ("22999", "<<Unknown error>>"),
    ("22P01", "Floating point exception"),
    ("22P02", "Invalid text representation"),
    ("22P03", "Invalid binary representation"),
    ("22P04", "Bad copy file format"),
    ("22P05", "Untranslatable character"),
    ("22P06", "<<Unknown error>>"),
    ("23000", "Integrity constraint violation"),
    ("23001", "Restrict violation"),
    ("23502", "Not null violation"),
    ("23503", "Foreign key violation"),
    ("23505", "Unique violation"),
    ("23514", "Check violation"),
    ("23P01", "<<Unknown error>>"),
    ("24000", "Invalid cursor state"),
    ("25000", "Invalid transaction state"),
    ("25001", "Active sql transaction"),
    ("25002", "Branch transaction already active"),
    ("25003", "Inappropriate access mode for branch transaction"),
    (
        "25004",
        "Inappropriate isolation level for branch transaction",
    ),
    ("25005", "No active sql transaction for branch transaction"),
    ("25006", "Read only sql transaction"),
    ("25007", "Schema and data statement mixing not supported"),
    ("25008", "Held cursor requires same isolation level"),
    ("25P01", "No active sql transaction"),
    ("25P02", "In failed sql transaction"),
    ("25P03", "<<Unknown error>>"),
    ("25P04", "<<Unknown error>>"),
    ("26000", "Invalid sql statement name"),
    ("27000", "Triggered data change violation"),
    ("28000", "Invalid authorization specification"),
    ("28P01", "<<Unknown error>>"),
    ("2B000", "Dependent privilege descriptors still exist"),
    ("2BP01", "Dependent objects still exist"),
    ("2D000", "Invalid transaction termination"),
    ("2F000", "Sql routine exception"),
    ("2F002", "Modifying sql data not permitted"),
    ("2F003", "Prohibited sql statement attempted"),
    ("2F004", "Reading sql data not permitted"),
    ("2F005", "Function executed no return statement"),
    ("34000", "Invalid cursor name"),
    ("38000", "External routine exception"),
    ("38001", "Containing sql not permitted"),
    ("38002", "Modifying sql data not permitted"),
    ("38003", "Prohibited sql statement attempted"),
    ("38004", "Reading sql data not permitted"),
    ("39000", "External routine invocation exception"),
    ("39001", "Invalid sqlstate returned"),
    ("39004", "Null value not allowed"),
    ("39P01", "Trigger protocol violated"),
    ("39P02", "Srf protocol violated"),
    ("39P03", "<<Unknown error>>"),
    ("3B000", "Savepoint exception"),
    ("3B001", "Invalid savepoint specification"),
    ("3D000", "Invalid catalog name"),
    ("3F000", "Invalid schema name"),
    ("40000", "Transaction rollback"),
    ("40001", "Serialization failure"),
    ("40002", "Transaction integrity constraint violation"),
    ("40003", "Statement completion unknown"),
    ("40P01", "Deadlock detected"),
    ("42000", "Syntax error or access violation"),
    ("42501", "Insufficient privilege"),
    ("42601", "Syntax error"),
    ("42602", "Invalid name"),
    ("42611", "Invalid column definition"),
    ("42622", "Name too long"),
    ("42701", "Duplicate column"),
    ("42702", "Ambiguous column"),
    ("42703", "Undefined column"),
    ("42704", "Undefined object"),
    ("42710", "Duplicate object"),
    ("42712", "Duplicate alias"),
    ("42723", "Duplicate function"),
    ("42725", "Ambiguous function"),
    ("42803", "Grouping error"),
    ("42804", "Datatype mismatch"),
    ("42809", "Wrong object type"),
    ("42830", "Invalid foreign key"),
    ("42846", "Cannot coerce"),
    ("42883", "Undefined function"),
    ("428C9", "<<Unknown error>>"),
    ("42939", "Reserved name"),
    ("42P01", "Undefined table"),
    ("42P02", "Undefined parameter"),
    ("42P03", "Duplicate cursor"),
    ("42P04", "Duplicate database"),
    ("42P05", "Duplicate prepared statement"),
    ("42P06", "Duplicate schema"),
    ("42P07", "Duplicate table"),
    ("42P08", "Ambiguous parameter"),
    ("42P09", "Ambiguous alias"),
    ("42P10", "Invalid column reference"),
    ("42P11", "Invalid cursor definition"),
    ("42P12", "Invalid database definition"),
    ("42P13", "Invalid function definition"),
    ("42P14", "Invalid prepared statement definition"),
    ("42P15", "Invalid schema definition"),
    ("42P16", "Invalid table definition"),
    ("42P17", "Invalid object definition"),
    ("42P18", "Indeterminate datatype"),
    ("42P19", "<<Unknown error>>"),
    ("42P20", "<<Unknown error>>"),
    ("42P21", "<<Unknown error>>"),
    ("42P22", "<<Unknown error>>"),
    ("44000", "WITH CHECK OPTION violation"),
    ("53000", "Insufficient resources"),
    ("53100", "Disk full"),
    ("53200", "Out of memory"),
    ("53300", "Too many connections"),
    ("53400", "<<Unknown error>>"),
    ("54000", "Program limit exceeded"),
    ("54001", "Statement too complex"),
    ("54011", "Too many columns"),
    ("54023", "Too many arguments"),
    ("55000", "Object not in prerequisite state"),
    ("55006", "Object in use"),
    ("55P02", "Cant change runtime param"),
    ("55P03", "Lock not available"),
    ("55P04", "<<Unknown error>>"),
    ("57000", "Operator intervention"),
    ("57014", "Query canceled"),
    ("57P01", "Admin shutdown"),
    ("57P02", "Crash shutdown"),
    ("57P03", "Cannot connect now"),
    ("57P04", "<<Unknown error>>"),
    ("57P05", "<<Unknown error>>"),
    ("58000", "<<Unknown error>>"),
    ("58030", "Io error"),
    ("58P01", "Undefined file"),
    ("58P02", "Duplicate file"),
    ("58P03", "<<Unknown error>>"),
    ("99999", "<<Unknown error>>"),
    ("F0000", "Config file error"),
    ("F0001", "Lock file exists"),
    ("HV000", "<<Unknown error>>"),
    ("HV001", "<<Unknown error>>"),
    ("HV002", "<<Unknown error>>"),
    ("HV004", "<<Unknown error>>"),
    ("HV005", "<<Unknown error>>"),
    ("HV006", "<<Unknown error>>"),
    ("HV007", "<<Unknown error>>"),
    ("HV008", "<<Unknown error>>"),
    ("HV009", "<<Unknown error>>"),
    ("HV00A", "<<Unknown error>>"),
    ("HV00B", "<<Unknown error>>"),
    ("HV00C", "<<Unknown error>>"),
    ("HV00D", "<<Unknown error>>"),
    ("HV00J", "<<Unknown error>>"),
    ("HV00K", "<<Unknown error>>"),
    ("HV00L", "<<Unknown error>>"),
    ("HV00M", "<<Unknown error>>"),
    ("HV00N", "<<Unknown error>>"),
    ("HV00P", "<<Unknown error>>"),
    ("HV00Q", "<<Unknown error>>"),
    ("HV00R", "<<Unknown error>>"),
    ("HV010", "<<Unknown error>>"),
    ("HV014", "<<Unknown error>>"),
    ("HV021", "<<Unknown error>>"),
    ("HV024", "<<Unknown error>>"),
    ("HV090", "<<Unknown error>>"),
    ("HV091", "<<Unknown error>>"),
    ("HV0ZZ", "<<Unknown error>>"),
    ("P0000", "Plpgsql error"),
    ("P0001", "Raise exception"),
    ("P0002", "<<Unknown error>>"),
    ("P0003", "<<Unknown error>>"),
    ("P0004", "<<Unknown error>>"),
    ("WH001", "<<Unknown error>>"),
    ("XX000", "Internal error"),
    ("XX001", "Data corrupted"),
    ("XX002", "Index corrupted"),
    ("XX999", "<<Unknown error>>"),
    ("WH000", "<<Unknown error>>"),
    ("WH002", "<<Unknown error>>"),
    ("WH003", "<<Unknown error>>"),
    ("WH009", "<<Unknown error>>"),
    ("ABCDE", "<<Unknown error>>"),
    ("12345", "<<Unknown error>>"),
    ("ZZZZZ", "<<Unknown error>>"),
    ("US001", "<<Unknown error>>"),
    ("AB000", "<<Unknown error>>"),
    ("P9999", "<<Unknown error>>"),
];

/// The text PDO gives `state`, where it has been read.
pub(crate) fn class_text(state: &str) -> Option<&'static str> {
    CLASS_TEXTS
        .iter()
        .find(|(s, _)| *s == state)
        .map(|&(_, t)| t)
}

/// What whp does not write of an error.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Unwritten(pub String);

/// The severity as libpq writes it.
fn severity(s: PgSeverity) -> &'static str {
    match s {
        PgSeverity::Panic => "PANIC",
        PgSeverity::Fatal => "FATAL",
        PgSeverity::Error => "ERROR",
        PgSeverity::Warning => "WARNING",
        PgSeverity::Notice => "NOTICE",
        PgSeverity::Debug => "DEBUG",
        PgSeverity::Info => "INFO",
        PgSeverity::Log => "LOG",
    }
}

/// The error's text, `query` the statement the server's position counts into: each line libpq
/// writes, ended by a newline but the last.
pub(crate) fn text(e: &PgDatabaseError, query: &str) -> Result<String, Unwritten> {
    let mut out = format!("{}:  {}\n", severity(e.severity()), e.message());
    match e.position() {
        None => {}
        Some(PgErrorPosition::Original(at)) => out.push_str(&line_at(query, at)?),
        Some(PgErrorPosition::Internal { .. }) => {
            return Err(Unwritten(
                "a PostgreSQL error placed in a statement the server ran inside another, whose QUERY line libpq writes"
                    .into(),
            ));
        }
    }
    for (label, field) in [
        ("DETAIL", e.detail()),
        ("HINT", e.hint()),
        ("CONTEXT", e.r#where()),
    ] {
        if let Some(f) = field {
            out.push_str(&format!("{label}:  {f}\n"));
        }
    }
    out.pop();
    Ok(out)
}

/// The width of a character on a screen, where whp counts it: one for each character of the
/// Latin, Greek and Cyrillic scripts but their combining marks.
fn width(c: char) -> Option<usize> {
    match c {
        '\u{20}'..='\u{7e}'
        | '\u{a0}'..='\u{2ff}'
        | '\u{370}'..='\u{482}'
        | '\u{48a}'..='\u{52f}' => Some(1),
        _ => None,
    }
}

/// The `LINE` and caret lines for position `at`, counted in characters from 1, in `query`.
fn line_at(query: &str, at: usize) -> Result<String, Unwritten> {
    let chars: Vec<char> = query.chars().collect();
    let Some(loc) = at.checked_sub(1).filter(|&l| l <= chars.len()) else {
        return Ok(String::new());
    };
    let start = chars[..loc]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |p| p + 1);
    let end = chars[loc..]
        .iter()
        .position(|&c| c == '\n')
        .map_or(chars.len(), |p| loc + p);
    let number = 1 + chars[..start].iter().filter(|&&c| c == '\n').count();
    let line: Vec<char> = chars[start..end]
        .iter()
        .map(|&c| if c == '\t' { ' ' } else { c })
        .collect();
    if let Some(c) = line.iter().find(|&&c| width(c).is_none()) {
        return Err(Unwritten(format!(
            "a PostgreSQL error's LINE holding {c:?}, whose width on a screen whp does not count"
        )));
    }
    let caret = loc - start;
    let (mut from, mut to) = (0, line.len());
    if line.len() > SHOWN {
        if caret < SHOWN - RIGHT {
            to = SHOWN;
        } else {
            to = line.len().min(caret + RIGHT);
            from = to.saturating_sub(SHOWN);
        }
    }
    let prefix = format!("LINE {number}: ");
    let mut out = prefix.clone();
    let cut_start = from > 0;
    if cut_start {
        out.push_str("...");
    }
    out.extend(&line[from..to]);
    if to < line.len() {
        out.push_str("...");
    }
    out.push('\n');
    let pad = prefix.len() + if cut_start { 3 } else { 0 } + (caret - from);
    out.push_str(&" ".repeat(pad));
    out.push_str("^\n");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_shown_whole_or_cut_where_libpq_cuts_it() {
        assert_eq!(
            line_at("select * from nope", 15).unwrap(),
            format!("LINE 1: select * from nope\n{}^\n", " ".repeat(22))
        );
        assert_eq!(
            line_at("select 1,\n  2,\n  3 4", 20).unwrap(),
            "LINE 3:   3 4\n            ^\n"
        );
        let long = format!("select {}1 1 + {}2", "1 + ".repeat(40), "2 + ".repeat(40));
        let got = line_at(&long, 170).unwrap();
        let (l, c) = got.split_once('\n').unwrap();
        assert_eq!(
            l,
            format!("LINE 1: ...{}1 1 + 2 + 2 ...", "1 + ".repeat(12))
        );
        assert_eq!(c, format!("{}^\n", " ".repeat(61)));
    }
}
