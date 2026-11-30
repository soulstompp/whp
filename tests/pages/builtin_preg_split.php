<?php
// preg_split: limits, its three flags alone and together, empty matches, and subjects PHP's
// PCRE does not take.
function show($label, $r) {
    echo $label, ': ', json_encode($r), ' | ', preg_last_error(), "\n";
}

show('basic', preg_split('/,/', 'a,b,,c'));
foreach ([2, 1, 0, -1, -3] as $limit) {
    show("limit $limit", preg_split('/,/', 'a,b,,c', $limit));
}
show('no empty', preg_split('/,/', ',a,b,,c,', -1, PREG_SPLIT_NO_EMPTY));
show('no empty, limit', preg_split('/,/', ',a,b,,c,', 2, PREG_SPLIT_NO_EMPTY));
show('delim', preg_split('/(,)(x)?/', 'a,b,xc', -1, PREG_SPLIT_DELIM_CAPTURE));
show('delim no empty', preg_split('/(,)(x)?/', 'a,b,xc', -1, PREG_SPLIT_DELIM_CAPTURE | PREG_SPLIT_NO_EMPTY));
show('delim empty group', preg_split('/()(,)/', 'a,b', -1, PREG_SPLIT_DELIM_CAPTURE));
show('delim empty group, no empty', preg_split('/()(,)/', 'a,b', -1, PREG_SPLIT_DELIM_CAPTURE | PREG_SPLIT_NO_EMPTY));
show('delim unset', preg_split('/(x)?(,)/', 'a,b', -1, PREG_SPLIT_DELIM_CAPTURE));
show('delim unset offsets', preg_split('/(x)?(,)/', 'a,b', -1, PREG_SPLIT_DELIM_CAPTURE | PREG_SPLIT_OFFSET_CAPTURE));
show('delim empty offsets', preg_split('/()(,)/', 'a,b', -1, PREG_SPLIT_DELIM_CAPTURE | PREG_SPLIT_OFFSET_CAPTURE));
show('offsets', preg_split('/,/', 'a,b,,c', -1, PREG_SPLIT_OFFSET_CAPTURE));
show('offsets delim', preg_split('/(,)/', 'a,b', -1, PREG_SPLIT_OFFSET_CAPTURE | PREG_SPLIT_DELIM_CAPTURE));
show('all three', preg_split('/(,)/', ',a,,b', -1, 7));
show('limit delim', preg_split('/(,)/', 'a,b,c', 2, PREG_SPLIT_DELIM_CAPTURE));
show('limit no empty delim', preg_split('/(,)/', ',,a,b,c', 2, PREG_SPLIT_DELIM_CAPTURE | PREG_SPLIT_NO_EMPTY));
show('other flags', preg_split('/,/', 'a,b', -1, 8));
show('flags -1', preg_split('/,/', 'a,b', -1, -1));
show('limit 1, no empty, empty', preg_split('/,/', '', 1, PREG_SPLIT_NO_EMPTY));
show('limit 1, offsets', preg_split('/,/', 'a,b', 1, PREG_SPLIT_OFFSET_CAPTURE));

echo "-- empty matches\n";
show('//', preg_split('//', 'abc'));
show('// no empty', preg_split('//', 'abc', -1, PREG_SPLIT_NO_EMPTY));
show('//u no empty', preg_split('//u', 'aéc', -1, PREG_SPLIT_NO_EMPTY));
show('//u', preg_split('//u', 'aéc'));
show('x*', preg_split('/x*/', 'axbc'));
show('x* limit', preg_split('/x*/', 'axbc', 2));
show('empty subject', preg_split('/,/', ''));
show('empty subject, no empty', preg_split('/,/', '', -1, PREG_SPLIT_NO_EMPTY));
show('empty both', preg_split('//', ''));
show('K', preg_split('/a\Kb/', 'xabyabz'));
show('lookahead', preg_split('/(?=b)/', 'abab'));
show('$', preg_split('/$/', "a\nb"));
show('$m', preg_split('/$/m', "a\nb"));
show('crlf', preg_split('/(*CRLF)x*/', "a\r\nb"));
show('words', preg_split('/[\s,]+/', "hypertext language, programming"));
show('chars u', preg_split('//u', 'héllo', -1, PREG_SPLIT_NO_EMPTY | PREG_SPLIT_OFFSET_CAPTURE));

echo "-- errors\n";
show('bad', preg_split('/,/u', "a,\xff"));
preg_match('/a/u', "\xff");
show('limit 1 resets', preg_split('/a/', 'bab', 1));
preg_match('/a/u', "\xff");
$r = preg_split('/a/u', "b\xff", 1);
show('limit 1 takes it', strlen($r[0]));
