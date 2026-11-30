<?php
// A closure's use of a variable that is not set: PHP's warning on the line the variable is
// written on, and null taken.
echo "a\n";
$f = function ()
    use (
        $one,
        $two
    )
{
    var_dump($one, $two, isset($one));
};
$f();
$e = error_get_last();
echo $e['type'], ' ', $e['message'], ' ', $e['line'], "\n";
$g = @function () use ($three) { return $three; };
var_dump($g());
echo error_get_last()['message'], "\n";
function h() {
    $k = 1;
    return function () use ($k, $missing) { return [$k, $missing]; };
}
var_dump(h()());
class C { function m() { return static function () use ($q) { return $q; }; } }
var_dump((new C)->m()());
$r = function () use (&$byref, $after) { return [$byref, $after]; };
var_dump($r());
$a = fn() => $nothere;
var_dump($a());
$z = function () use ($zz) { $zz = 3; return $zz; };
var_dump($z(), $z());
$set_later = function () use ($late) { return $late; };
$late = 'now';
var_dump($set_later());
error_reporting(0);
$y = function () use ($yy) { return $yy; };
var_dump($y());
echo error_get_last()['message'], "\n";
echo "end\n";
