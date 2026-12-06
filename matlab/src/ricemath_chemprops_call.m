function [out, err] = ricemath_chemprops_call(name, varargin)
    % RICEMATH_CHEMPROPS_CALL Call one function of the C library through the MEX gateway.
    %   out = ricemath_chemprops_call(name, in1, in2, ...)
    %
    %   name: char, a function name of the gateway table, or the command 'version'.
    %   in1, in2, ...: real arrays, as the wrapper of that function documents.
    %   out: the result; errors have the identifier ricemath:chemprops:<kind name>.
    %   [out, err] returns an empty result and the C error detail on failure.
    %   err is empty on success; malformed gateway arguments still throw.
    %   A plain function on the path: Octave does not find private functions of a namespace.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if strcmp(name, 'version')
        out = ricemath_chemprops_mex(name, varargin{:});
        err = [];
        return
    end
    [out, err] = ricemath_chemprops_mex(name, varargin{:});
    if nargout < 2 && ~isempty(err)
        error(['ricemath:chemprops:' err.kind_name], '%s', err.message);
    end
end
