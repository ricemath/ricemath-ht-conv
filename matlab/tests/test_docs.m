function test_docs()
    % TEST_DOCS Check the documented script, output, and exported function list.
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run through test_docs with run_tests');
end

%!function check_output(expected, actual)
%!  want = strsplit(expected, char(10), 'collapsedelimiters', false);
%!  got = strsplit(actual, char(10), 'collapsedelimiters', false);
%!  for k = 1:max(numel(want), numel(got))
%!    assert(k <= numel(want) && k <= numel(got), 'example output line %d missing', k);
%!    assert(strcmp(want{k}, got{k}), 'example output line %d: expected "%s", got "%s"', ...
%!           k, want{k}, got{k});
%!  end
%!endfunction

%!test
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! block = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
%! assert(~isempty(block), 'missing MATLAB example block');
%! assert(strcmp(block{1}, script), 'documented script differs from example.m');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! output = regexp(doc, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
%! assert(~isempty(output), 'missing expected output block');
%! actual = evalc(script);
%! check_output(output{1}, actual);
%! names = ricemath_htconv_mex('functions');
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(doc, ['`rm_htconv_' names{k} '`'])), ...
%!          'document omits C export %s', names{k});
%!   assert(~isempty(strfind(doc, ['`ricemath.htconv.' names{k} '('])), ...
%!          'document omits MATLAB call %s', names{k});
%! end

%!test
%! caught = false;
%! try
%!   check_output(sprintf('first\nsecond\n'), sprintf('first\nchanged\n'));
%! catch err
%!   caught = ~isempty(strfind(err.message, 'line 2'));
%! end
%! assert(caught, 'a changed output line must fail and identify its line');
