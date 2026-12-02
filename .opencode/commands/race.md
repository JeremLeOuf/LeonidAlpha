---
description: Execute one focused optimization pass using scout -> patch -> verifier
agent: build
---
Target optimization: $ARGUMENTS

Execute these 3 steps strictly in order:
1. Spawn `@scout` to find the exact file, function, and line numbers for "$ARGUMENTS". Do NOT read entire files yourself.
2. Apply the minimal `edit` diff to fix ONLY that single bottleneck. Never rewrite full files.
3. Spawn `@verifier` to run `cargo check`. If `@verifier` reports an error, fix it and re-verify once.
4. Summarize the diff in 2 bullet points and stop.
