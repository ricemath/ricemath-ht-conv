Start: read AGENTS.md, check state of matlab work (struct support) on branch.
Plan: gen_mex.py adds propagate table + mex 'measured' command; .m wrapper does plain call then measured; tests via octave + rust test + docs.
Done: gen_mex.py propagate table, mex 'measured' command, .m measured path (works in octave). Next: octave test test_measured.m vs reference tsv, docs/matlab.md section, gate checks.
Tests pass in octave (test_measured 8/8); docs section added. Next: gate steps (gen check, lint, miss_hit, C lint), CHANGELOG.
Lint clean (mh_*, gcc, clang-tidy, cppcheck); octave tests pass; changelog added. Next: rust docs tests + final commit.
