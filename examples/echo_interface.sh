#!/bin/bash
#
#     rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
#     This toolkit aims to be reliable, simple, performant, and standards compliant.
#     Copyright (C) 2025  Luis M. Santos, M.D.
#     Copyright (C) 2025  MedicalMasses L.L.C.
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
OUTPUT="./demo/tmp/interface/$(uuidgen | tr '[:upper:]' '[:lower:]').out"

echo "Running Echo Interface test..."
echo "Setting up Interface Chain"
./target/release/rumtk-v2-interface --port 45555 --local > "$OUTPUT" &
sleep 3
./target/release/rumtk-v2-interface --port 45556 --local | ./target/release/rumtk-v2-interface --outbound --port 45555 --local &
sleep 5

echo "Pushing Message through PIPEs!"
cat ./examples/hl7/sample_hl7.hl7 | ./target/release/rumtk-v2-interface --outbound --local --port 45556

echo "Clean up"
sleep 10
pkill -i -e -f rumtk-v2-interface
ls -ltr ./demo/tmp/interface
sync "$OUTPUT"
cat "$OUTPUT"
sleep 1

echo ""
check_diff "$OUTPUT" ./examples/hl7/sample_hl7.hl7
