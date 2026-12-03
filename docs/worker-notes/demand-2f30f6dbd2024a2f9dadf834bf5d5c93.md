Implement the Perl distribution skeleton and its strict lint configuration.
Add the requested Perl checks to the end of the existing project gate.
Start with the distribution test, verify its failure, then implement the six Perl files.
Run focused validation and the complete gate; leave git writes to the launcher.
The new distribution test failed because the module was absent; the skeleton and metadata are now written. Next add gate checks and run the installed Perl linters.
The focused test passes. Strict lint required an explicit main package and Carp in the test; those are fixed. Gate steps and the sole AGENTS quality item are added; full gate validation starts next.
Perlcritic and the 10 distribution assertions pass. Simulated missing modules/checkers reach SKIPPED and GATE GREEN; five malformed lint suppressions and a zero-exit POD warning are rejected. The full gate is running through existing checks.
