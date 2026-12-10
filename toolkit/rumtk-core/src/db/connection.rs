/*
 *     rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
 *     This toolkit aims to be reliable, simple, performant, and standards compliant.
 *     Copyright (C) 2026  Luis M. Santos, M.D. <lsantos@medicalmasses.com>
 *     Copyright (C) 2026  MedicalMasses L.L.C. <contact@medicalmasses.com>
 *
 *     This program is free software: you can redistribute it and/or modify
 *     it under the terms of the GNU General Public License as published by
 *     the Free Software Foundation, either version 3 of the License, or
 *     (at your option) any later version.
 *
 *     This program is distributed in the hope that it will be useful,
 *     but WITHOUT ANY WARRANTY; without even the implied warranty of
 *     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 *     GNU General Public License for more details.
 *
 *     You should have received a copy of the GNU General Public License
 *     along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
use crate::base::RUMString;
use crate::serde::{RUMDeJson, RUMSerJson};
use rumtk_arena::base::rumtk_format;
use std::num::NonZeroU32;

pub const DEFAULT_WORKER_COUNT: NonZeroU32 = NonZeroU32::new(1).unwrap(); ///< Number of workers to use for database connections

///
/// Connection Type enum to list the kinds of SQL connections supported by the toolkit.
/// Currently, we define SQLite as the only supported connection type.
///
/// TODO: Add support for PostgresSQL and MySQL connections.
///
#[derive(Default, Debug, Clone, RUMSerJson, RUMDeJson, PartialEq)]
pub enum SQLConnectionType {
    #[default]
    SQLite,
    PostgreSQL,
    MySQL,
}

///
/// Connection options struct to hold the connection type, connection string, and options for the SQL connection.
/// We can then generate the correct URI for the SQL connection to configure the SQL driver.
///
/// # Examples
/// ## Usage
/// ```
/// use rumtk_core::db::{SQLConnectionOptions, SQLConnectionType};
///
/// let options = SQLConnectionOptions::new(SQLConnectionType::SQLite, None, None, None);
/// let options_url = options.uri();
///
/// assert_eq!(options_url, "sqlite::memory:", "Wrong URI generated for SQLite connection");
/// ```
///
#[derive(Debug, Clone, RUMSerJson, RUMDeJson, PartialEq)]
pub struct SQLConnectionOptions {
    pub connection_type: SQLConnectionType,
    pub connection: Option<RUMString>,
    pub options: Option<RUMString>,
    pub workers: Option<NonZeroU32>,
}

impl SQLConnectionOptions {
    pub fn new(connection_type: SQLConnectionType, connection_str: Option<RUMString>, options: Option<RUMString>, workers: Option<NonZeroU32>) -> Self {
        let connection = match connection_type {
            SQLConnectionType::SQLite => match connection_str {
                Some(connection_str) => Some(connection_str),
                None => Some(":memory:".to_string()),                   //Default to in-memory database for SQLite
            },
            _ => connection_str,
        };
        Self {
            connection_type,
            connection,
            options,
            workers
        }
    }

    /// Generate the URI for the SQL connection to configure the SQL driver.
    /// The format for [SQLite](https://www.sqlite.org/uri.html) as supported by [sqlx](https://docs.rs/sqlx/latest/sqlx/sqlite/struct.SqliteConnectOptions.html):
    /// - `sqlite:<connection>?<options>`
    /// - `sqlite:<connection>`
    /// - `sqlite::memory:` (in-memory database)
    pub fn uri(&self) -> RUMString {
        let connection_type = match self.connection_type {
            SQLConnectionType::SQLite => "sqlite:",
            SQLConnectionType::PostgreSQL => "postgresql://",
            SQLConnectionType::MySQL => "mysql://",
        };
        let connection = match &self.connection {
            Some(connection) => connection,
            None => "",
        };
        match &self.options {
            Some(options) => rumtk_format!("{connection_type}{connection}?{options}"),
            None => rumtk_format!("{connection_type}{connection}"),
        }
    }

    pub fn is_in_memory(&self) -> bool {
        match self.connection_type {
            SQLConnectionType::SQLite => self.connection.as_ref().unwrap_or(&"".to_string()) == ":memory:",
            _ => false,
        }
    }
}

impl Default for SQLConnectionOptions {
    fn default() -> Self {
        Self::new(SQLConnectionType::SQLite, None, None, Some(DEFAULT_WORKER_COUNT))
    }
}

