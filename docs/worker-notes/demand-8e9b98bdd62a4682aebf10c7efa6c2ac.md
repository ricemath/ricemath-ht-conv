Start: run gate, find failing (fail 23 node tests, likely fixture manifest sha / generator), fix.
Fixed gen_package.py: split template strings were separate statements (NameError); parenthesised. ruff clean, check_lints ok. Gate prereq tests fail here: R at /usr/bin, tests expect ~/.local/rlang/bin (env).
