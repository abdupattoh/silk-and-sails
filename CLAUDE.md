# Working on this repository

The owner reads the code through `llm/silk-and-sails-source.txt`, so it must be ready as soon as
the code is, before the slow steps.

1. Once per clone: `git config core.hooksPath tools/hooks`. Each commit then rewrites the one-file
   copy and `llm/VERSION.txt` and includes them.
2. As soon as a code change is written and passes `cargo check`: commit, push, and hand over
   `llm/silk-and-sails-source.txt`.
3. Then do the slow work: `cargo test --release`, measurements, `./build-web.sh`, screenshots.
   Commit fixes the same way.

The publish workflow runs the tests first, so a push that fails them does not reach the web page.
Say which tests and measurements are still pending when handing over the file.
