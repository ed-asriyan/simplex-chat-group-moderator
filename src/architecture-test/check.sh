#!/bin/sh
# The project's architecture check: the rules of the method's *Components and glue*, on the source of every
# crate of `src/` (the ports, the glue, the components and the apps), one check per language of the code.
set -e
cd "$(dirname "$0")"
(cd rust && cargo test --quiet)
(cd javascript && node --test architecture.test.mjs)
