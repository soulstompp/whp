<?php
// preg_match: groups set, unset in the middle and unset at the end; by number and by name;
// flags, offsets and the errors a call leaves.
function show($label, $r, $m) {
    echo $label, ': ';
    var_dump($r);
    echo json_encode($m), ' | ', preg_last_error(), ' ', preg_last_error_msg(), "\n";
}

show('trailing', preg_match('/(a)(b)?(c)?/', 'xa', $m), $m);
show('middle', preg_match('/(a)(b)?(c)/', 'xac', $m), $m);
show('null', preg_match('/(a)(b)?(c)?/', 'xa', $m, PREG_UNMATCHED_AS_NULL), $m);
show('offsets', preg_match('/(a)(b)?(c)?/', 'xac', $m, PREG_OFFSET_CAPTURE), $m);
show('both', preg_match('/(a)(b)?(c)?/', 'xa', $m, PREG_OFFSET_CAPTURE | PREG_UNMATCHED_AS_NULL), $m);
show('none', preg_match('/z/', 'xa', $m), $m);
show('empty', preg_match('//', '', $m), $m);
show('empty subject', preg_match('/^$/', '', $m), $m);
show('alternation', preg_match('/(a)|b/', 'b', $m, PREG_OFFSET_CAPTURE), $m);

echo "-- names\n";
show('P', preg_match('/(?P<year>\d{4})-(?P<mon>\d\d)/', 'on 2026-11', $m), $m);
show('angle', preg_match('/(?<w>\w+)@(?<h>\w+)?/', 'me@', $m), $m);
show('quote', preg_match("/(?'a'x)?(?'b'y)/", 'y', $m), $m);
show('angle null', preg_match('/(?<x>a)(?<y>b)?/', 'xa', $m, PREG_UNMATCHED_AS_NULL), $m);
show('trailing names', preg_match('/(?<n>a)(?<m>b)?(?<o>c)?/', 'a', $m), $m);
show('J first', preg_match('/(?<n>a)|(?<n>b)/J', 'a', $m), $m);
show('J second', preg_match('/(?<n>a)|(?<n>b)/J', 'b', $m), $m);
show('J null', preg_match('/(?<n>a)|(?<n>b)/J', 'a', $m, PREG_UNMATCHED_AS_NULL), $m);
show('J offsets', preg_match('/(?<n>a)|(?<n>b)/J', 'b', $m, PREG_OFFSET_CAPTURE), $m);
show('branch reset', preg_match('/(?|(a)|(b))/', 'b', $m), $m);
show('reset names', preg_match('/(?|(?<n>a)|(?<n>b))/', 'b', $m), $m);
show('mark', preg_match('/(a)?(*MARK:x)b/', 'b', $m), $m);
show('mark offsets', preg_match('/(*MARK:x)b/', 'b', $m, PREG_OFFSET_CAPTURE), $m);
show('K', preg_match('/a\Kb/', 'ab', $m, PREG_OFFSET_CAPTURE), $m);
show('K empty', preg_match('/(?=ab)a\K/', 'ab', $m, PREG_OFFSET_CAPTURE), $m);

echo "-- offsets\n";
show('1', preg_match('/a/', 'aaa', $m, PREG_OFFSET_CAPTURE, 1), $m);
show('-1', preg_match('/a/', 'aaa', $m, PREG_OFFSET_CAPTURE, -1), $m);
show('-10', preg_match('/a/', 'aaa', $m, PREG_OFFSET_CAPTURE, -10), $m);
show('at the end', preg_match('/a/', 'aaa', $m, 0, 3), $m);
show('past the end', preg_match('/a/', 'aaa', $m, 0, 4), $m);
show('largest', preg_match('/a/', 'a', $m, 0, PHP_INT_MAX), $m);
show('least but one', preg_match('/a/', 'a', $m, 0, PHP_INT_MIN + 1), $m);
show('empty, -1', preg_match('/a/', '', $m, 0, -1), $m);
show('empty, past', preg_match('//', '', $m, 0, 1), $m);
show('^ at 1', preg_match('/^a/', 'aaa', $m, 0, 1), $m);
show('\G at 1', preg_match('/\Ga/', 'baa', $m, 0, 1), $m);
show('behind 1', preg_match('/(?<=b)a/', 'baa', $m, PREG_OFFSET_CAPTURE, 1), $m);

echo "-- UTF-8\n";
show('u', preg_match('/(.)(.)/u', 'éa', $m, PREG_OFFSET_CAPTURE), $m);
$m = 'kept';
show('bad', preg_match('/a/u', "\xff", $m), $m);
show('bad offset', preg_match('/a/u', 'é', $m, 0, 1), $m);
show('good after', preg_match('/a/u', 'a'), null);
show('bad behind', preg_match('/a/u', "\xffa", $m, 0, 1), $m);
show('bad behind, looked at', preg_match('/(?<=.)a/u', "\xffa", $m, 0, 1), $m);

echo "-- flags\n";
foreach ([1, 2, 3, -1, 257, 128, 1024, 768, 65536] as $f) {
    try {
        show("flags $f", preg_match('/a/', 'a', $m, $f), $m);
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), ' | ', json_encode($m), "\n";
    }
}
try {
    preg_match('/a/', 'a', $m, 0, PHP_INT_MIN);
} catch (ValueError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}

echo "-- where the matches go\n";
$a = ['m' => 1];
preg_match('/(b)/', 'abc', $a['m']);
echo json_encode($a), "\n";
$r = &$ref;
preg_match('/(c)/', 'abc', $ref);
echo json_encode($r), "\n";
preg_match(pattern: '/(?<x>b)/', subject: 'abc', matches: $named, flags: PREG_OFFSET_CAPTURE);
echo json_encode($named), "\n";
preg_match('/b/', 'abc', flags: PREG_OFFSET_CAPTURE);
echo preg_last_error_msg(), "\n";
function inner() {
    preg_match('/(.)(.)/', 'xy', $local);
    return $local;
}
echo json_encode(inner()), "\n";
echo isset($fresh) ? 'set' : 'unset', ' ';
preg_match('/q/', 'a', $fresh);
var_dump($fresh);
