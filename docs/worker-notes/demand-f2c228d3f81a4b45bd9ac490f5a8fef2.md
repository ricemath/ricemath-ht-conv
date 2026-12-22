This attempt addresses the generator post-check findings in the existing fin-efficiency implementation.
Read PLAN.md and AGENTS.md, then inspect the two oracle generators and their typing conventions.
Make the smallest changes that satisfy pyright and vulture without changing generated reference values.
Run focused validation and the declared project gate; record the results here.
Reproduced all three findings; replaced object addition with mp.fadd and global precision writes with scoped workdps contexts. Pyright and vulture now pass; wrapped two lines for Ruff and started reference regeneration and focused Rust tests.
