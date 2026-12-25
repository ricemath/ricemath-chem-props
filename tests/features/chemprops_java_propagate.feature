Feature: Java measured values and C propagation bindings
  Scenario: Construct measured and exact inputs
    Given a finite nonnegative standard deviation
    When a caller constructs Measured or uses Measured.exact(x)
    Then the record preserves the value and standard deviation, or supplies zero for an exact input

  Scenario: Reject invalid standard deviations
    Given a negative, infinite or NaN standard deviation
    When a caller constructs Measured
    Then the binding exception identifies std_dev and the kind INVALID_INPUT

  Scenario: Propagate independent and correlated inputs
    Given the Java functions marked in scope
    When their Propagate methods run with arrays and an omitted or explicit correlation matrix
    Then each calls its C _propagate function and returns value, standard deviation and gradient

  Scenario: Preserve native errors and output availability
    Given a C propagation error or an unavailable output
    When Java reports the error or a caller reads the unavailable output
    Then the exception names the reason, isAvailable() is false and the gradient stays readable

  Scenario: Expose and log a propagation warning once
    Given a native near_limit result
    When Java returns it
    Then warnings() and toString() expose the warning and one System.Logger WARNING is logged

  Scenario: Check propagation task guardrails
    Given the child changes
    When the new tests run and the changes are checked
    Then each new test finishes in under one minute and only java/, tools/ and tests/ change
