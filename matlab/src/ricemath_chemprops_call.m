function [out, err] = ricemath_chemprops_call(name, varargin)
    % RICEMATH_CHEMPROPS_CALL Call one function of the C library through the MEX gateway.
    %   One output throws ricemath:chemprops:<kind name> on a C failure.
    %   Two outputs return [] and the error detail; err is [] on success.
    %   Malformed gateway arguments throw in both forms.
    %   Kept on the path because Octave cannot find private namespace functions.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if strcmp(name, 'version')
        out = ricemath_chemprops_mex(name, varargin{:});
        err = [];
    else
        [out, err] = ricemath_chemprops_mex(name, varargin{:});
    end
    if nargout < 2 && ~isempty(err)
        error(['ricemath:chemprops:' err.kind_name], '%s', err.message);
    end
end
