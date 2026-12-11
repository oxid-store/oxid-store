# Common start of every scenario: load the helpers, find the running harness, sign in as admin.
SCEN_DIR="$(cd "$(dirname "${BASH_SOURCE[1]}")" && pwd)"
# shellcheck source=../lib.sh
. "$SCEN_DIR/../lib.sh"
harness_load || exit 2
admin_login || exit 2
SUF="$(rand 5)"
