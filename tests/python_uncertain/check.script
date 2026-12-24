"""Offline checks of the measured Python path; run by tests/python_uncertain.rs (not a pytest file)."""

import inspect
import sys
import warnings

sys.path.insert(0, sys.argv[1])
import pyrmathchemprops as p
from pyrmathchemprops import _uncertain as U


class V:
    """Offline test double: an offset `val` from its nominal; supports the caller's operators."""

    def __init__(self, nominal, std_dev, val=0.0, cov=None):
        self.nominal, self.std_dev, self.val = nominal, std_dev, val
        if cov is not None:
            self.covariance = cov

    def __sub__(self, other):
        return V(self.nominal, self.std_dev, self.val + self.nominal - other)

    def __rmul__(self, g):
        return V(0.0, 0.0, g * self.val)

    def __radd__(self, other):
        return V(0.0, 0.0, self.val + (other.val if isinstance(other, V) else other))


V.__add__ = V.__radd__


def grad(i):
    h = 1e-6
    hi = [3.0, 5.0]
    lo = [3.0, 5.0]
    hi[i] += h
    lo[i] -= h
    return (p.lorentz_sigma(*hi) - p.lorentz_sigma(*lo)) / (2 * h)


# Preserve plain Python calls.
sig = inspect.signature(p.lorentz_sigma)
assert list(sig.parameters) == ["sigma_i", "sigma_j"] and sig.return_annotation is float
assert p.lorentz_sigma(3.0, 5.0) == p.lorentz_sigma(sigma_i=3.0, sigma_j=5.0)
assert "pyrmathuncertain" not in sys.modules
for bad in ("x", None):
    try:
        p.lorentz_sigma(bad, 1.0)
    except (TypeError, ValueError):
        pass
    else:
        raise AssertionError("plain error lost")

# Propagate measured inputs: gradient from the C call, mixed inputs, exact inputs.
plain = p.lorentz_sigma(3.0, 5.0)
one = p.lorentz_sigma(V(3.0, 0.1, 1.0), 5.0)
assert abs(one.val - plain - grad(0)) < 1e-6, one.val
both = p.lorentz_sigma(V(3.0, 0.1, 1.0), V(5.0, 0.2, 1.0))
assert abs(both.val - plain - grad(0) - grad(1)) < 1e-6
exact = p.lorentz_sigma(V(3.0, 0.0, 1.0), V(5.0, 0.0, 1.0))
assert exact == plain
assert p.lorentz_sigma_f32(V(3.0, 0.1, 1.0), 5.0) is not None

# Correlations: identity default without covariance, supplied matrix with covariance.
seen = []
original = U._correlation


def spy(args, sigmas):
    result = original(args, sigmas)
    seen.append(result)
    return result


U._correlation = spy
p.lorentz_sigma(V(3.0, 0.1), V(5.0, 0.2))
assert seen[-1] is None, seen
a = V(3.0, 0.1, cov=lambda o: 0.5 * 0.1 * 0.2)
p.lorentz_sigma(a, V(5.0, 0.2))
assert seen[-1] is not None and abs(seen[-1][1] - 0.5) < 1e-12 and seen[-1][0] == 1.0, seen
U._correlation = original

# Input limits: a bad std_dev names std_dev; an invalid nominal keeps the binding error.
for bad in (-1.0, float("inf"), float("nan")):
    try:
        p.lorentz_sigma(V(3.0, bad), 5.0)
    except ValueError as error:
        assert "std_dev" in str(error)
    else:
        raise AssertionError("std_dev accepted")
assert issubclass(U.NearLimitWarning, UserWarning)
try:
    p.lorentz_sigma(V(-1.0, 0.1), 5.0)
except p.InvalidInputError:
    pass
else:
    raise AssertionError("invalid nominal accepted")
with warnings.catch_warnings(record=True) as caught:
    warnings.simplefilter("always")
    try:
        p.lorentz_sigma(V(0.05, 0.1), 5.0)
    except p.ChemPropsError:
        pass
    for w in caught:
        assert issubclass(w.category, U.NearLimitWarning) and "sigma_i" in str(w.message)

print("OK")
