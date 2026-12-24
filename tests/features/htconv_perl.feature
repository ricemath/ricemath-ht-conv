Feature: Perl measured arguments
  The Perl test is perl/t/30-measured.t (run by tools/gate.sh and make test). The plain checks are
  perl/t/01-smoke.t to perl/t/04-fin.t. The page checks are perl/t/20-docs.t and tools/check_pages.py.

  Scenario: Plain Perl calls remain unchanged
  Scenario: Perl measured calls match the reference
  Scenario: Perl propagates independent inputs
  Scenario: Perl rejects invalid measurements
  Scenario: Perl reports input limits
  Scenario: Perl preserves complete corner gradients
  Scenario: Perl isolates jumps
  Scenario: Perl pages explain measured calls
