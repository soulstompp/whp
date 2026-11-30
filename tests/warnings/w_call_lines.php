<?php
// A call spanning lines: a call PHP answers alone names the line its last argument leaves and
// reads its variables there; one it runs as a call of its own reads them on the call's line,
// after its other arguments, and shows no frame once it has warned of one; any other call, a
// user function's, a method's and a framed built-in's, names the call's line.
function t($l) {
    try { $l(); } catch (Throwable $e) {
        echo get_class($e), " line ", $e->getLine(), ":";
        foreach ($e->getTrace() as $f) echo " ", $f['function'], "@", $f['line'] ?? '-';
        echo "\n";
    }
}
function u($x) { return $x; }
class C { function m($x) { return $x; } static function s($x) { throw new Exception("s"); } }
echo strlen(
  null
), "\n";
echo strlen(
  $u1
), "\n";
t(function () { return strlen(
  []
); });
t(function () { return count(
  1
); });
t(function () { return sizeof(
  $u2
); });
t(function () { return array_key_exists(
  [],
  []
); });
t(function () { return get_class(
  1
); });
echo strval(
  []
), "\n";
echo intval(
  new stdClass
), "\n";
t(function () { return implode(
  ",",
  $u3
); });
t(function () { return in_array(
  1,
  $u4
); });
var_dump(str_contains(
  $u5,
  "b"
));
var_dump(substr(
  "abc",
  $u6
));
$x = 1;
var_dump(in_array($x, [$x = 5]));
$a = [];
var_dump(str_contains($u7, $a[9] ?? "") , str_contains($u8, $a[8]));
var_dump(max(
  $u9,
  1
));
var_dump(trim(
  $u10
));
var_dump(in_array(
  $u11,
  ["a", "b"]
));
var_dump(str_repeat(
  "x",
  $u12
));
t(function () { return str_repeat(
  "x",
  -1
); });
echo u(
  $u13
), "\n";
echo (new C)->m(
  $u14
), "\n";
t(function () { return C::s(
  1
); });
t(function () { return strlen(
  string: []
); });
echo "end\n";
