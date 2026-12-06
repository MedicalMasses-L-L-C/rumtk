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
use crate::components::form::{props::InputProps, FormElementBuilder, FormElements};
use crate::SharedAppState;

pub fn simple_login(builder: FormElementBuilder, state: &SharedAppState) -> FormElements {
    vec![
        builder(
            "label",
            "Username",
            InputProps {
                id: Some("username_label"),
                for_element: Some("username_input"),
                typ: Some("text"),
                placeholder: Some("text"),
                aria_label: Some("Utility Selection for Basic Benchmark"),
                ..Default::default()
            },
            "f18"
        ),
        builder(
            "input",
            "",
            InputProps {
                id: Some("username_input"),
                typ: Some("text"),
                placeholder: Some("Username"),
                aria_label: Some("User name"),
                required: true,
                ..Default::default()
            },
            "f18"
        ),
        builder(
            "label",
            "Password",
            InputProps {
                id: Some("password_label"),
                for_element: Some("password_input"),
                placeholder: Some("text"),
                aria_label: Some("Password field!"),
                ..Default::default()
            },
            "f18"
        ),
        builder(
            "input",
            "",
            InputProps {
                id: Some("password_input"),
                typ: Some("text"),
                placeholder: Some("Username"),
                aria_label: Some("User name"),
                required: true,
                ..Default::default()
            },
            "f18"
        ),
        builder(
            "input",
            "",
            InputProps {
                id: Some("basic_start"),
                typ: Some("submit"),
                value: Some("Start"),
                aria_label: Some("Start Basic Benchmark"),
                ..Default::default()
            },
            "f18"
        )
    ]
}