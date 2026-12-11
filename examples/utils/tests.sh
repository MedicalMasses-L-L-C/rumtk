#!/bin/bash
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

ERROR_IMATEAPOT=418

function check_diff() {
    local OUTPUT="$1"
    local EXPECTED="$2"

    local DIFF=$( diff <(cat "$EXPECTED") <(cat "$OUTPUT") )

    if [ "$DIFF" != "" ]; then
        echo "Values mismatch!"
        echo ">>>>>>>>>>>>>>>>Input"
        cat -A "$EXPECTED"
        echo ""
        echo ">>>>>>>>>>>>>>>>Output"
        cat -A "$OUTPUT"
        echo ""
        echo ">>>>>>>>>>>>>>>>Diff"
        echo "$DIFF"
        exit $ERROR_IMATEAPOT
    fi
}
