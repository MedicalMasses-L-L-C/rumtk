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
use crate::components::html::{markdown, Markdown};
use crate::defaults::PARAMS_CONTENTS;
use crate::utils::defaults::{
    DEFAULT_NO_TEXT, DEFAULT_TEXT_ITEM, PARAMS_CSS_CLASS, PARAMS_TYPE, SECTION_TEXT,
};
use crate::utils::types::{SharedAppState, URLParams, URLPath};
use crate::utils::DEFAULT_TEXTMAP;
use crate::{rumtk_web_get_config, rumtk_web_get_config_string, rumtk_web_get_text_item, rumtk_web_params_map, ComponentResult, RUMWebTemplate, RUMWebTemplateSafe};
use crate::rumtk_core::strings::RUMString;

#[derive(RUMWebTemplate, Debug, Clone)]
#[template(
    source = "
        {% if custom_css_enabled %}
            <link href='/static/components/formatted_label.css' rel='stylesheet'>
        {% endif %}
        <div class='formatted-label-{{css_class}}'>
            {{md}}
        </div>
    ",
    ext = "html"
)]
pub struct FormattedLabel {
    md: Markdown,
    css_class: RUMString,
    custom_css_enabled: bool,
}

impl RUMWebTemplateSafe for FormattedLabel {}

pub fn formatted_label<'a>(
    _path_components: URLPath<'a, 'a>,
    params: URLParams<'a>,
    state: SharedAppState,
) -> ComponentResult<FormattedLabel> {
    let typ = rumtk_web_get_text_item!(params, PARAMS_TYPE, DEFAULT_TEXT_ITEM);
    let css_class = rumtk_web_get_text_item!(params, PARAMS_CSS_CLASS, DEFAULT_TEXT_ITEM).to_string();

    let custom_css_enabled = rumtk_web_get_config!(state).flags.custom_css;

    let text_store = rumtk_web_get_config_string!(state, SECTION_TEXT);
    let itm = rumtk_web_get_text_item!(&text_store, typ, &DEFAULT_TEXTMAP);
    let desc = rumtk_web_get_text_item!(&itm, "description", DEFAULT_NO_TEXT);

    let md_params = rumtk_web_params_map!([(PARAMS_CONTENTS, desc)]);
    let html = markdown(
        _path_components,
        md_params.get_inner(),
        state.clone()
    )?;

    Ok(FormattedLabel {
        md: html,
        css_class,
        custom_css_enabled
    })
}
