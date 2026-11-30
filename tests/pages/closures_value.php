<?php
// Closures as values: dumped, compared, stored.
function named($a) { return $a; }
echo "4: "; var_dump(strlen(...));
echo "5: "; var_dump(named(...));
echo "6: "; $f = function () {}; $g = $f; var_dump($f === $g, $f == $g);
echo "7: "; $f = function () {}; $g = function () {}; var_dump($f === $g, $f == $g);
echo "8: "; var_dump(strlen(...) == strlen(...), strlen(...) === strlen(...));
echo "9: "; $f = function () {}; var_dump($f instanceof Closure, is_callable($f), is_object($f), gettype($f));
echo "10: "; $f = function () {}; echo get_class($f), "\n";
echo "11: "; $a = [fn($x) => $x + 1, fn($x) => $x * 2]; echo $a[0](3), $a[1](3), "\n";
echo "12: "; $a = ['k' => fn() => "v"]; echo $a['k'](), "\n";
echo "13: "; $f = function () {}; $g = clone $f; var_dump($f == $g, $f === $g);
echo "15: "; $f = function () {}; var_export($f); echo "\n";
echo "16: "; $f = function () {}; var_dump((bool) $f);
echo "20: "; $f = fn() => 1; var_dump(spl_object_id($f) > 0);
echo "22: "; $f = Closure::fromCallable('strtoupper'); echo $f("ab"), "\n";
echo "23: "; $f = Closure::fromCallable('named'); var_dump($f);
echo "24: "; $f = function () {}; $s = [$f]; var_dump(in_array($f, $s, true), in_array(function () {}, $s));
echo "25: "; class K { function m() {} static function s() {} } var_dump((new K)->m(...)); var_dump(K::s(...));
echo "28: "; $f = function () { return 1; }; $f2 = function () { return 1; }; $m = [spl_object_id($f) !== spl_object_id($f2)]; var_dump($m[0]);
