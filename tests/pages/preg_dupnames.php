<?php
// A name several groups share under (?J): in a match's array it keeps its first place and takes
// the last of its groups that is set; in preg_match_all's pattern order, its last group.
$cases = [
    ['/(?J)(?:(?<g>foo)|(?<g>bar))/', ['foo', 'bar']],
    ['/(?J)(?:(?<g>foo)|(?<g>bar))(?<h>baz)/', ['foobaz', 'barbaz']],
    ['/(?J)(?<g>a)?(?<g>b)?c/', ['c', 'ac', 'bc', 'abc']],
    ['/(?J)(?<g>a)?(?<g>b)?(?<h>c)/', ['c', 'ac', 'bc', 'abc']],
    ['/(?J)(?:(?<g>a)|(?<g>b)|(?<g>c))(d)?/', ['a', 'b', 'c', 'ad', 'bd', 'cd']],
    ['/(?J)(?<g>x)?(?:(?<g>a)|(?<g>b))(d)?/', ['a', 'b', 'xa', 'xbd', 'bd']],
];
foreach ($cases as [$re, $subjects]) {
    foreach ($subjects as $s) {
        foreach ([0, PREG_UNMATCHED_AS_NULL, PREG_OFFSET_CAPTURE, PREG_UNMATCHED_AS_NULL | PREG_OFFSET_CAPTURE] as $flags) {
            preg_match($re, $s, $m, $flags);
            echo $re, " ", $s, " ", $flags, ": ", json_encode($m), "\n";
        }
    }
    $all = implode(' ', $subjects);
    preg_match_all($re, $all, $m);
    echo json_encode($m), "\n";
    preg_match_all($re, $all, $m, PREG_SET_ORDER);
    echo json_encode($m), "\n";
    preg_match_all($re, $all, $m, PREG_SET_ORDER | PREG_UNMATCHED_AS_NULL);
    echo json_encode($m), "\n";
}
