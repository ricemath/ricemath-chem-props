% Invented coefficients and contributions, not property data.
% Copyright (c) 2026 Kevin J. Rice
pressure = ricemath.chemprops.antoine_pressure(4.5, 1500, -60, 400);
fprintf('Antoine pressure: %.12g\n', pressure);
cp = ricemath.chemprops.dippr_100([2 0.5 0 0 0], 300);
fprintf('DIPPR heat capacity: %.12g\n', cp);
tb = ricemath.chemprops.joback_tb(single(25));
fprintf('Joback boiling temperature: %.12g\n', tb);
conductivity = ricemath.chemprops.eucken_conductivity(30, 20, 1e-5);
fprintf('Eucken conductivity: %.12g\n', conductivity);
[unused, err] = ricemath.chemprops.antoine_pressure(1, 2, 3, -4);
fprintf('Error: %.12g %s (%s)\n', err.status, err.kind_name, err.field);
