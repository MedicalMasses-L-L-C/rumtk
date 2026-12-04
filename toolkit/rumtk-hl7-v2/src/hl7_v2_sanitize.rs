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
use crate::hl7_v2_constants::V2_SEGMENT_TERMINATOR;
use rumtk_core::base::RUMResult;
use rumtk_core::buffers::{buffer_replace_in_place, buffer_trim, RUMBuffer};
use rumtk_core::rumtk_string_escape;
use rumtk_core::strings::{string_escape, string_try_decode, RUMString, RUMStringConversions, ASCII_ESCAPE_PREFIX_UPPER};

pub const MIN_ASCII_READABLE: u8 = 32;
pub const MAX_ASCII_READABLE: u8 = 126;

pub const ALLOWED_NONPRINT_ASCII: &[char; 3] = &[
    '\t',    //Tab
    '\n',    //Line Feed
    '\r'     //Carriage Return
];

///
/// Sanitizes incoming raw HL7 V2 message. In particular, this method ensures that the message
/// only contains [V2_SEGMENT_TERMINATOR](V2_SEGMENT_TERMINATOR) as the newline terminator
/// instead of a mixture of `\r\r`, `\r\n`, and `\n`.
///
/// These are all of the filters applied to ensure the message is pristine:
/// 1. Transform `\n` -> `\r`
/// 2. ASCII whitespace trimming
/// 3. Attempt decoding from incoming byte sequence to `UTF-8`. No matter what character set is used, we try hard to transform to UTF-8 which is the default in Rust and modern dev.
/// 4. Escape any special characters that are not allowed in HL7 V2 messages. The format is `c` -> `\X####...`.
///
///
/// ## Section 2.7.3 Escape sequences supporting multiple character sets
///
/// ```text
/// The following HL7 escape sequences are defined to support multiple character sets for fields,
/// components and sub-components that are defined as data types FT, ST, and TX. They allow HL7
/// parsers to use escape codes (defined in the standards used below), without breaking, and without being
/// non-conformant to the HL7 escape paradigm defined in this section.
///
/// \Cxxyy\     single-byte character set escape sequence with two hexadecimal values, xx and yy, that
/// indicate the escape sequence defined for one of the character repertoires supported for the current
/// message (i.e., ISO-IR xxx).
///
/// \Mxxyyzz\   multi-byte character set escape sequence with three hexadecimal values, xx, yy and zz. zz
/// is optional.
///```
///
/// ### Note
///
/// People have already created the conversion tables for the different encodings
/// but auto detection of encoding is not 100% reliable. Care should be taken when using
/// the resulting string.
///
/// ### Single-byte character sets:
/// ```text
///-      \C2842\ISO-IR6 G0 (ISO 646 : ASCII)
///-      \C2D41\ISO-IR100 (ISO 8859 : Latin Alphabet 1)
///-      \C2D42\ISO-IR101 (ISO 8859 : Latin Alphabet 2)
///-      \C2D43\ISO-IR109 (ISO 8859 : Latin Alphabet 3)
///-      \C2D44\ISO-IR110 (ISO 8859 : Latin Alphabet 4)
///-      \C2D4C\ISO-IR144 (ISO 8859 : Cyrillic)
///-      \C2D47\ISO-IR127 (ISO 8859 : Arabic)
///-      \C2D46\ISO-IR126 (ISO 8859 : Greek)
///-      \C2D48\ISO-IR138 (ISO 8859 : Hebrew)
///-      \C2D4D\ISO-IR148 (ISO 8859 : Latin Alphabet 5)
///-      \C284A\ISO-IR14 (JIS X 0201 -1976: Romaji)
///-      \C2949\ISO-IR13 (JIS X 0201 : Katakana)
/// ```
/// ### Multi-byte codes:
/// ```text
///-      \M2442\ISO-IR87 (JIS X 0208 : Kanji, hiragana and katakana)
///-      \M242844\ISO-IR159 (JIS X 0212 : Supplementary Kanji)
/// ```
///
/// ## Section 2.7.6 Hexadecimal
///
///```text
/// When the hexadecimal escape sequence (\Xdddd...\) is used the X SHALL be followed by 1 or more
/// pairs of hexadecimal digits (0, 1, . . . , 9, A, . . . , F). Consecutive pairs of the hexadecimal digits
/// represent 8-bit binary values. The interpretation of the data is entirely left to an agreement between the
/// sending and receiving applications that is beyond the scope of this Standard.
/// ```
///
///
/// ## Example
///
/// ```
/// use rumtk_core::buffers::buffer_to_str;
/// use rumtk_core::buffers::*;
/// use rumtk_hl7_v2::hl7_v2_sanitize::hl7_v2_sanitize;
///
/// const RAW_MSG: &str = r"MSH|^~\\&#|NIST EHR^2.16.840.1.113883.3.72.5.22^ISO|NIST EHR Facility^2.16.840.1.113883.3.72.5.23^ISO|NIST Test Lab APP^2.16.840.1.113883.3.72.5.20^ISO|NIST Lab Facility^2.16.840.1.113883.3.72.5.21^ISO|20130211184101-0500||OML^O21^OML_O21|NIST-LOI_9.0_1.1-GU_PRU|T|2.5.1|||AL|AL|||||LOI_Common_Component^LOI BaseProfile^2.16.840.1.113883.9.66^ISO~LOI_GU_Component^LOI GU Profile^2.16.840.1.113883.9.78^ISO~LAB_PRU_Component^LOI PRU Profile^2.16.840.1.113883.9.82^ISO
/// PID|1||PATID14567^^^NIST MPI&2.16.840.1.113883.3.72.5.30.2&ISO^MR||Hernandez^Maria^^^^^L||19880906|F||2054-5^Black or   African American^HL70005|3248 E  FlorenceAve^^Huntington Park^CA^90255^^H||^^PH^^^323^5825421|||||||||H^Hispanic or Latino^HL70189
/// ORC|NW|ORD231-1^NIST EHR^2.16.840.1.113883.3.72.5.24^ISO|||||||20130116090021-0800|||134569827^Feller^Hans^^^^^^NPI&2.16.840.1.113883.4.6&ISO^L^^^NPI
/// OBR|1|ORD231-1^NIST EHR^2.16.840.1.113883.3.72.5.24^ISO||34555-3^Creatinine 24H renal clearance panel^LN^^^^^^CreatinineClearance|||201301151130-0800|201301160912-0800||||||||134569827^Feller^Hans^^^^^^NPI&2.16.840.1.113883.4.6&ISO^L^^^NPI
/// DG1|1||I10^Essential (primary) hypertension^I10C^^^^^^Hypertension, NOS|||F|||||||||2
/// DG1|2||O10.93^Unspecified pre-existing hypertension complicating the puerperium^I10C^^^^^^Pregnancy with chronic hypertension|||W|||||||||1
/// OBX|1|CWE|67471-3^Pregnancy status^LN^1903^Pregnancy status^99USL^2.44^^Isthe patient pregnant?||Y^Yes^HL70136^1^Yes, confirmed less than 12 weeks^99USL^2.5.1^^early pregnancy (pre 12 weeks)||||||O|||20130115|||||||||||||||SCI
/// OBX|2|NM|3167-4^Volume of   24   hour Urine^LN^1904^Urine Volume of 24 hour collection^99USL^2.44^^Urine Volume 24hour collection||1250|mL^milliliter^UCUM^ml^mililiter^L^1.7^^ml|||||O|||20130116|||||||||||||||SCI
/// OBX|3|NM|3141-9^Body weight Measured^LN^BWm^Body weight Measured^99USL^2.44^^patient weight measured in kg||59.5|kg^kilogram^UCUM|||||O|||20130116|||||||||||||||SCI
/// SPM|1|S-2312987-1&NIST EHR&2.16.840.1.113883.3.72.5.24&ISO||276833005^24 hour urine sample (specimen)^SCT^UR24H^24hr Urine^99USL^^^24 hour urine|||||||||||||201301151130-0800^201301160912-0800
/// SPM|2|S-2312987-2&NIST EHR&2.16.840.1.113883.3.72.5.24&ISO||119297000^Blood Specimen^SCT|||||||||||||201301160912-0800
/// OBR|2|ORD231-2^NIST EHR^2.16.840.1.113883.3.72.5.24^ISO||21482-5^Protein [Mass/volume] in 24 hour Urine^LN^^^^^^24 hour Urine Protein|||201301151130-0800|201301160912-0800||||||||134569827^Feller^Hans^^^^^^NPI&2.16.840.1.113883.4.6&ISO^L^^^NPI";
///
/// const EXPECTED: &str = r"MSH|^~\\&#|NIST EHR^2.16.840.1.113883.3.72.5.22^ISO|NIST EHR Facility^2.16.840.1.113883.3.72.5.23^ISO|NIST Test Lab APP^2.16.840.1.113883.3.72.5.20^ISO|NIST Lab Facility^2.16.840.1.113883.3.72.5.21^ISO|20130211184101-0500||OML^O21^OML_O21|NIST-LOI_9.0_1.1-GU_PRU|T|2.5.1|||AL|AL|||||LOI_Common_Component^LOI BaseProfile^2.16.840.1.113883.9.66^ISO~LOI_GU_Component^LOI GU Profile^2.16.840.1.113883.9.78^ISO~LAB_PRU_Component^LOI PRU Profile^2.16.840.1.113883.9.82^ISO\r
/// PID|1||PATID14567^^^NIST MPI&2.16.840.1.113883.3.72.5.30.2&ISO^MR||Hernandez^Maria^^^^^L||19880906|F||2054-5^Black or   African American^HL70005|3248 E  FlorenceAve^^Huntington Park^CA^90255^^H||^^PH^^^323^5825421|||||||||H^Hispanic or Latino^HL70189\r
/// ORC|NW|ORD231-1^NIST EHR^2.16.840.1.113883.3.72.5.24^ISO|||||||20130116090021-0800|||134569827^Feller^Hans^^^^^^NPI&2.16.840.1.113883.4.6&ISO^L^^^NPI\r
/// OBR|1|ORD231-1^NIST EHR^2.16.840.1.113883.3.72.5.24^ISO||34555-3^Creatinine 24H renal clearance panel^LN^^^^^^CreatinineClearance|||201301151130-0800|201301160912-0800||||||||134569827^Feller^Hans^^^^^^NPI&2.16.840.1.113883.4.6&ISO^L^^^NPI\r
/// DG1|1||I10^Essential (primary) hypertension^I10C^^^^^^Hypertension, NOS|||F|||||||||2\r
/// DG1|2||O10.93^Unspecified pre-existing hypertension complicating the puerperium^I10C^^^^^^Pregnancy with chronic hypertension|||W|||||||||1\r
/// OBX|1|CWE|67471-3^Pregnancy status^LN^1903^Pregnancy status^99USL^2.44^^Isthe patient pregnant?||Y^Yes^HL70136^1^Yes, confirmed less than 12 weeks^99USL^2.5.1^^early pregnancy (pre 12 weeks)||||||O|||20130115|||||||||||||||SCI\r
/// OBX|2|NM|3167-4^Volume of   24   hour Urine^LN^1904^Urine Volume of 24 hour collection^99USL^2.44^^Urine Volume 24hour collection||1250|mL^milliliter^UCUM^ml^mililiter^L^1.7^^ml|||||O|||20130116|||||||||||||||SCI\r
/// OBX|3|NM|3141-9^Body weight Measured^LN^BWm^Body weight Measured^99USL^2.44^^patient weight measured in kg||59.5|kg^kilogram^UCUM|||||O|||20130116|||||||||||||||SCI\r
/// SPM|1|S-2312987-1&NIST EHR&2.16.840.1.113883.3.72.5.24&ISO||276833005^24 hour urine sample (specimen)^SCT^UR24H^24hr Urine^99USL^^^24 hour urine|||||||||||||201301151130-0800^201301160912-0800\r
/// SPM|2|S-2312987-2&NIST EHR&2.16.840.1.113883.3.72.5.24&ISO||119297000^Blood Specimen^SCT|||||||||||||201301160912-0800\r
/// OBR|2|ORD231-2^NIST EHR^2.16.840.1.113883.3.72.5.24^ISO||21482-5^Protein [Mass/volume] in 24 hour Urine^LN^^^^^^24 hour Urine Protein|||201301151130-0800|201301160912-0800||||||||134569827^Feller^Hans^^^^^^NPI&2.16.840.1.113883.4.6&ISO^L^^^NPI";
///
/// let mut data = RUMBuffer::from(RAW_MSG.as_bytes());
/// let sanitized = hl7_v2_sanitize(&mut data).unwrap();
///
/// assert_eq!(
///     buffer_to_str(&sanitized).unwrap(),
///     EXPECTED.replace("\n", "").replace("\\r", "\r"),
///     "V2Message's sanitize method removed unintended contents instead of duplicated newlines. Size {} vs. {}",
///     RAW_MSG.len(),
///     sanitized.len()
/// );
/// ```
///
#[inline(always)]
pub fn hl7_v2_sanitize(data: &[u8]) -> RUMResult<RUMBuffer> {
    let mut data_copy = RUMBuffer::from(data);
    buffer_replace_in_place(&mut data_copy, &['\n' as u8], &['\r' as u8]);
    let trimmed = buffer_trim(&data_copy);
    let utf8 = string_try_decode(trimmed)?;
    let escaped = hl7_v2_escape(&utf8);
    Ok(escaped.to_buffer())
}

///
///
///
/// # Example
/// ```
/// use crate::rumtk_hl7_v2::hl7_v2_sanitize::hl7_v2_escape;
///
/// let input = "I ❤ my wife!";
/// let expected = "I \\X2764 my wife!";
/// let escaped = hl7_v2_escape(input);
///
/// assert_eq!(escaped, expected, "Sequence escaped improperly! Got: {}", escaped);
/// ```
///
#[inline(always)]
pub fn hl7_v2_escape(message: &str) -> RUMString {
    rumtk_string_escape!(message, ASCII_ESCAPE_PREFIX_UPPER)
}
