/*
 * rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
 * This toolkit aims to be reliable, simple, performant, and standards compliant.
 * Copyright (C) 2025  Luis M. Santos, M.D. <lsantos@medicalmasses.com>
 * Copyright (C) 2025  Ethan Dixon
 * Copyright (C) 2025  MedicalMasses L.L.C. <contact@medicalmasses.com>
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
use crate::{RenderedPageComponentsResult, SharedAppState};
use crate::rumtk_core::strings::RUMString;

const DEFAULT_INDEX_PAGE_HTML: &str = r"
        <h1>Hello World!</h1>
        <h2>If you are seeing this message, you have not registered your index page!</h2>
    ";

pub fn index(app_state: SharedAppState) -> RenderedPageComponentsResult {
    Ok(vec![RUMString::from(DEFAULT_INDEX_PAGE_HTML)])
}
