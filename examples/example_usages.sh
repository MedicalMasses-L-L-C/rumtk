#!/bin/bash
#
#     rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
#     This toolkit aims to be reliable, simple, performant, and standards compliant.
#     Copyright (C) 2026  Luis M. Santos, M.D. <lsantos@medicalmasses.com>
#     Copyright (C) 2026  MedicalMasses L.L.C. <contact@medicalmasses.com>
#
#     This program is free software: you can redistribute it and/or modify
#     it under the terms of the GNU General Public License as published by
#     the Free Software Foundation, either version 3 of the License, or
#     (at your option) any later version.
#
#     This program is distributed in the hope that it will be useful,
#     but WITHOUT ANY WARRANTY; without even the implied warranty of
#     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
#     GNU General Public License for more details.
#
#     You should have received a copy of the GNU General Public License
#     along with this program.  If not, see <https://www.gnu.org/licenses/>.
#
source ./examples/utils/tests.sh

echo "Running read V2, parse V2 test..."
OUTPUT="./demo/tmp/$(uuidgen | tr '[:upper:]' '[:lower:]').out"
cat ./examples/hl7/sanitized_large_message.v2 | ./target/release/rumtk-hl7-v2-parse > "$OUTPUT"
check_diff "$OUTPUT" ./examples/hl7/large_parsed_message.parsed

echo "Running read V2, parse V2, parse back to RAW V2 test..."
OUTPUT="./demo/tmp/$(uuidgen | tr '[:upper:]' '[:lower:]').out"
cat ./examples/hl7/sanitized_large_message.v2 | ./target/release/rumtk-hl7-v2-parse | ./target/release/rumtk-hl7-v2-parse > "$OUTPUT"
check_diff "$OUTPUT" ./examples/hl7/sanitized_generated_large_message.v2



