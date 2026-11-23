/*
 *     rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
 *     This toolkit aims to be reliable, simple, performant, and standards compliant.
 *     Copyright (C) 2026  Ian McDonald
 *     Copyright (C) 2026  Luis M. Santos, MD
 *     Copyright (C) 2026  MedicalMasses L.L.C.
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

///
/// # CLI Sanitize Utility
///
/// ## Usage:
///
///
///     cat BUILD_injectionDemo.html | .\target\debug\rumtk-sanitize --mode html
///
///
///  TODO:  Revisit macro's on September 25th (if it is not the 25th still do this)
///  TODO:  Rebuild the interface args
///

use rumtk_core::base::{RUMResult, RUMVec};
use rumtk_core::buffers::buffer_to_str;
use rumtk_core::regex::filter_ansi_escape_sequences;
use rumtk_core::rumtk_cli_process;
use rumtk_core::strings::RUMArrayConversions;

use rumtk_hl7_v2::hl7_v2_sanitize::sanitize_v2;
use rumtk_web::utils::sanitize_html;

fn main() {
    rumtk_cli_process!(
        ///
        /// Specifies command line script to execute on message.
        ///
        /// The `ansi` option filters out ANSI escape sequences from the message. It can be weaponized per this DefCon recording!
        /// [DEF CON 31 - Weaponizing Plain Text ANSI Escape Sequences as a Forensic Nightmare - STÖK](https://www.youtube.com/watch?v=3T2Al3jdY38)
        ///
        #[arg(short, long, value_parser = clap::builder::PossibleValuesParser::new(["html", "html_relaxed", "ansi", "hl7", ""]))]
        mode: Option<String>,
        Message(|data: RUMVec<u8>, args: &RUMTKInterfaceArgs| -> RUMResult<RUMVec<u8>> {
            match &args.mode {
                Some(mode) => {
                    let r = match mode.to_lowercase().as_str() {
                        "html" => sanitize_html(buffer_to_str(data.as_slice())?, false).into(),
                        "html_relaxed" => sanitize_html(&data.as_slice().to_string()?, true).into(),
                        "ansi" => filter_ansi_escape_sequences(buffer_to_str(data.as_slice())?)?.into(), //ANSI Escape Sequences can be weaponized!
                        "hl7" => sanitize_v2(data.clone().as_mut_slice()).into(),
                        _ => return Err("Invalid mode".into()),
                    };
                    Ok(r)
                },
                None => Ok(sanitize_html(&data.as_slice().to_string()?, false).into()),
            }
        })
    );
}
