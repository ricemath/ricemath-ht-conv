Plan: remove lint exceptions in listed files, fix code, lower baseline. Start by viewing sites.
uncertain.rs: 4 lints fixed, indexing_slicing kept w/ reason; next tests/uncertain_u.rs, C, go
tests/uncertain_u.rs split into helpers; next: verify, then C/go, baseline
go done; next C, xll, baseline
xll.c NOLINT kept (token paste use, reason expanded); now C test
