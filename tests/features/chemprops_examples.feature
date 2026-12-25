Feature: Plain and measured calls in the language pages
  Scenario: Present plain calls first
    Given the Python and R user pages
    When their sections are read
    Then the plain quick start comes first and a later section shows both forms
  Scenario: Verify complete function coverage
    Given docs/uncertainty-scope.md and the Python page
    When the in-scope functions are listed
    Then each one has a section on the Python page
