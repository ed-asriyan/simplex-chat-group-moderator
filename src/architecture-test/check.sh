#!/bin/sh
# The project's architecture check: the rules of the method's *Components and glue*, on the source of every
# component and app of `src/` (each component's ports and implementation, the web editor, and the apps), one check
# per language of the code.
set -e
cd "$(dirname "$0")"
(cd rust && cargo test --quiet)
(cd javascript && node --test architecture.test.mjs)
