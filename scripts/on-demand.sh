#!/usr/bin/env bash
# on-demand: checks that are not part of the gate, run when the thing they build is wanted.
#
#   ./scripts/on-demand.sh
#
# They were taken out of the gate (2027-01-02, operational efficiency: docs/context/operations/check-times.md) because the
# gate's length is a cost every change pays and none of these guards a rule:
#   tell owner_sheet  builds the owner's rating sheet (about a minute) and checks its shape.
set -euo pipefail
cd "$(dirname "$0")/.."
./scripts/cargo.sh test --release -p tell --test owner_sheet -- --ignored
