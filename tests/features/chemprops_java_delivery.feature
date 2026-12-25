Feature: Java uncertainty delivery
  Scenario: Present plain Java calls before uncertainty
    Given java/README.md
    When the section order is checked
    Then the plain example comes first and the Uncertainty section says plain calls do not change

  Scenario: Run the documented Java examples
    Given the documented Java examples
    When they compile and run offline
    Then the plain and measured calls give identical nominal bits

  Scenario: Verify Java scope and plain-call performance
    Given docs/uncertainty-scope.md
    When Java methods are counted
    Then each Propagate method has a measured overload

  Scenario: Verify generated files and page standards
    Given the completed changes
    When tools/check_pages.py runs
    Then it passes

  Scenario: Check combined delivery guardrails
    Given the combined changes
    When the change set is counted
    Then it stays within 3000 added lines, 50 new functions and 30 new files

  Scenario: Verify the final offline gate
    Given the completed head
    When tools/gate.sh runs offline
    Then it exits 0 and the last line is GATE GREEN
