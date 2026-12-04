function test_part1()
    % TEST_PART1 Tests of the MEX gateway and the generated wrappers, part 1.
    %   Run through run_tests.m from the repository root; the checks are the %! blocks below.
    %   Expected bits are not typed: RICEMATH_CHEM_PROPS_RESULTS names the results of one Rust run
    %   (the example fixture_results); each row holds the function number, the argument bits and
    %   the result bits of the Rust core, and the tests replay them through the wrappers.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function v = hex_double (hex)
%!  bytes = uint8 (hex2dec (reshape (hex, 2, []).'));
%!  v = typecast (fliplr (bytes(:).'), 'double');
%!endfunction

%!function assert_bits (got, hex)
%!  assert (typecast (double (got), 'uint8'), typecast (hex_double (hex), 'uint8'));
%!endfunction

%!function args = split_args (hex, layout)
%!  vals = cellfun (@hex_double, strsplit (hex, ','));
%!  args = cell (1, layout(1));
%!  pos = 1;
%!  for j = 1:layout(1)
%!    n = max (layout(1 + j), 1);
%!    args{j} = vals(pos:pos + n - 1);
%!    pos = pos + n;
%!  end
%!endfunction

%!function rows = native_rows (want, only)
%!  names = {'is_inchikey', 'cg_tc', 'cg_pc', 'cg_vc', 'cg_tb', 'cg_tm', 'cg_omega', ...
%!           'rackett_volume', 'rackett_volume_ref', 'costald_volume', 'dippr_100', ...
%!           'dippr_101', 'dippr_102', 'dippr_104', 'dippr_105', 'dippr_106', 'dippr_107', ...
%!           'group_sum', 'joback_tb', 'joback_tm', 'joback_tc', 'joback_pc', 'joback_vc', ...
%!           'joback_hf', 'joback_gf', 'joback_hvap', 'joback_hfus', 'joback_cp', ...
%!           'joback_viscosity', 'lydersen_tc', 'lydersen_pc', 'lydersen_vc', 'nasa7_cp_r', ...
%!           'nasa7_h_rt', 'nasa7_s_r', 'nasa9_cp_r', 'nasa9_h_rt', 'nasa9_s_r', 'shomate_cp', ...
%!           'shomate_enthalpy', 'shomate_entropy', 'letsou_stiel_viscosity', ...
%!           'chapman_enskog_viscosity', 'sato_riedel_conductivity', 'eucken_conductivity', ...
%!           'eucken_modified_conductivity', 'antoine_pressure', 'antoine_temperature', ...
%!           'wagner_pressure', 'wagner36_pressure', 'lee_kesler_pressure', ...
%!           'ambrose_walton_pressure', 'acentric_factor', 'lee_kesler_acentric', ...
%!           'watson_enthalpy', 'pitzer_enthalpy', 'riedel_enthalpy', 'chen_enthalpy', ...
%!           'parse_record', 'record_eval'};
%!  [bound, layout] = ricemath_chemprops_mex ('functions');
%!  lines = strsplit (fileread (getenv ('RICEMATH_CHEM_PROPS_RESULTS')), "\n");
%!  rows = struct ('name', {}, 'args', {}, 'bits', {});
%!  for k = 1:numel (lines)
%!    f = strsplit (lines{k}, "\t");
%!    if numel (f) < 8 || ! strcmp (f{1}, 'R') || ! strcmp (f{2}, 'f64')
%!      continue
%!    end
%!    name = names{str2double (f{3}) + 1};
%!    at = find (strcmp (bound, name));
%!    if isempty (at) || mod (str2double (f{7}), 256) != want
%!      continue
%!    end
%!    if nargin > 1 && ! strcmp (name, only)
%!      continue
%!    end
%!    rows(end + 1) = struct ('name', name, 'args', {split_args (f{5}, layout(at, :))}, ...
%!                            'bits', f{6});
%!  end
%!endfunction

%!test
%! rows = native_rows (0, 'cg_tc');
%! assert (! isempty (rows));
%! for k = 1:numel (rows)
%!   assert_bits (ricemath.chemprops.cg_tc (rows(k).args{:}), rows(k).bits);
%! end

%!test
%! rows = native_rows (0, 'antoine_pressure');
%! assert (! isempty (rows));
%! for k = 1:numel (rows)
%!   assert_bits (ricemath.chemprops.antoine_pressure (rows(k).args{:}), rows(k).bits);
%! end

%!test
%! rows = native_rows (0, 'dippr_100');
%! assert (! isempty (rows));
%! for k = 1:numel (rows)
%!   assert_bits (ricemath.chemprops.dippr_100 (rows(k).args{:}), rows(k).bits);
%! end

%!test
%! rows = native_rows (0, 'antoine_pressure');
%! a = rows(1).args;
%! out = ricemath.chemprops.antoine_pressure (a{1}, a{2}, a{3}, repmat (a{4}, 2, 3));
%! assert (size (out), [2 3]);
%! assert_bits (out(2, 3), rows(1).bits);
%! single_out = ricemath.chemprops.antoine_pressure (single (a{1}), a{2}, a{3}, a{4});
%! assert (class (single_out), 'single');
%! assert (double (single_out), hex_double (rows(1).bits), -1e-3);

%!test
%! rows = native_rows (1);
%! assert (! isempty (rows));
%! for k = 1:min (numel (rows), 20)
%!   id = '';
%!   try
%!     ricemath_chemprops_call (rows(k).name, rows(k).args{:});
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert (id, 'ricemath:chemprops:invalid_input');
%! end

%!test
%! text = fileread (fullfile (pwd, 'Cargo.toml'));
%! tok = regexp (text, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert (ricemath.chemprops.version (), tok{1});

%!test
%! [status, text] = system ('python3 -I tools/matlab/gen_mex.py --list');
%! assert (status, 0);
%! names = strsplit (strtrim (text), "\n");
%! assert (sort (names(:)), sort (ricemath_chemprops_mex ('functions')));
%! folder = fullfile (pwd, 'matlab', 'generated', '+ricemath', '+chemprops');
%! for k = 1:numel (names)
%!   assert (isfile (fullfile (folder, [names{k} '.m'])));
%! end
