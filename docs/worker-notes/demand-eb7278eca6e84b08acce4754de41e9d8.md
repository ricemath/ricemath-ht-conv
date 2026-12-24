Plan: continue existing Perl measured-argument work; check what exists (perl/lib, perl/t/30-measured.t, docs/perl.md, feature file, tests/test_bdd_htconv_perl.py).
Then run gate/perl tests and fix gaps against the 8 criteria.
Found Perl impl, docs, 30-measured.t already pass (perl -Ilib). Native lib not built here so other perl tests fail by env. Added tests/features/htconv_perl.feature. Done.
