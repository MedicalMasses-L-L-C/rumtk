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
///
/// Logo component module.
///
/// ## Accepts Parameters
/// * [PARAMS_SOURCE_URL] => URL from which to obtain the logo image. Defaults to `/static/img/logo.webp`.
/// * [PARAMS_CSS_CLASS] => Which variant of CSS styling to use. Defaults to `default` => `logo-default`.
///
use crate::utils::defaults::{PARAMS_CSS_CLASS, PARAMS_SOURCE_URL};
use crate::{ComponentResult, RUMWebTemplate};
use crate::rumtk_core::strings::RUMString;

#[derive(RUMWebTemplate, Debug, Clone)]
#[template(
    source = "
        <img src='{{ source }}' alt='{{alt|capitalize}}' class='{{ css_class }}' fetchpriority='high' loading='lazy' width='{{width}}px' height='{{height}}px'/>
    ",
    ext = "html"
)]
pub struct Img {
    source: RUMString,
    width: usize,
    height: usize,
    alt: RUMString,
    css_class: RUMString,
}

pub fn img<'a>(source: RUMString, width: usize, height: usize, alt: RUMString, css_class: RUMString) -> ComponentResult<Img> {

    Ok(Img {
        source,
        width,
        height,
        alt,
        css_class,
    })
}
