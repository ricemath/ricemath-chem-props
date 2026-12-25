Feature: Same-name Java overloads for uncertainty
  Scenario: Preserve plain Java calls
    Given existing plain calls with double and float arguments
    When Java compiles and runs them without casts
    Then overload resolution is unambiguous and the plain signatures and result bits are unchanged

  Scenario: Replay the uncertainty reference table
    Given tests/data/uncertain_reference.tsv and the in-scope Java methods
    When callers pass one Measured per input in plain-call order
    Then values and gradients agree with the table and nominal values match the plain result bit for bit

  Scenario: Handle exact inputs and temperature differences
    Given mixed exact and uncertain inputs or all exact inputs
    When the overloads run
    Then exact inputs add no variance and all exact inputs give zero standard deviation

  Scenario: Distinguish near limits from invalid nominal inputs
    Given an out-of-range nominal input
    When the overload runs
    Then the binding exception names the input

  Scenario: Preserve full gradients at corners
    Given the overloads call the Propagate methods with an omitted correlation matrix
    When propagation runs
    Then the result equals the Propagate result, so the C seam decisions and full gradients are kept

  Scenario: Handle jumps without reporting invalid uncertainty
    Given an overload that calls a Propagate method
    When the output is unavailable
    Then the Propagated result reports the reason as the Propagate method does

  Scenario: Check overload task guardrails
    Given the child changes
    When the new tests run and the changes are checked
    Then each new test finishes in under one minute and only java/, tools/ and tests/ change
