//! Reads the tables that are built into the crate: one record per line, fields separated by a tab,
//! `#` starts a comment line.

use crate::error::{Error, Result};

pub(crate) fn damaged(line: &str) -> Error {
    Error::DamagedTable { line: line.to_owned() }
}

pub(crate) fn rows(table: &'static str) -> impl Iterator<Item = &'static str> {
    table.lines().filter(|line| !line.starts_with('#') && !line.trim().is_empty())
}

pub(crate) fn fields<const N: usize>(line: &'static str) -> Result<[&'static str; N]> {
    <[&str; N]>::try_from(line.split('\t').collect::<Vec<_>>()).map_err(|_| damaged(line))
}

pub(crate) fn number(text: &str, line: &str) -> Result<f64> {
    text.parse().map_err(|_| damaged(line))
}
