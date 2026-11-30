<?php
// Calling through values: strings, arrays, objects, first-class callables, call_user_func.
function f($a = "d") { return "f" . $a; }
function g($a, $b) { return "$a-$b"; }
function &rf(array &$a) { return $a[0]; }
class M { static function s($x) { return "s$x"; } function i($x) { return "i$x"; } function __invoke($x) { return "inv$x"; } }
echo "1: "; $c = 'strlen'; echo $c("abc"), "\n";
echo "2: "; $c = 'f'; echo $c(), $c("x"), "\n";
echo "3: "; $c = 'F'; echo $c(1), "\n";
echo "4: "; $c = 'STRLEN'; echo $c("ab"), "\n";
echo "5: "; $c = '\f'; echo $c(2), "\n";
echo "6: "; echo call_user_func('f'), call_user_func('f', 3), "\n";
echo "7: "; echo call_user_func_array('g', [1, 2]), "\n";
echo "8: "; echo call_user_func_array('g', ['b' => 1, 'a' => 2]), "\n";
echo "9: "; echo call_user_func_array('g', [1, 'b' => 2]), "\n";
echo "11: "; echo call_user_func('g', b: 5, a: 6), "\n";
echo "12: "; echo call_user_func_array(fn($a, $b) => $a . $b, ['a', 'b']), "\n";
echo "13: "; $c = 'M::s'; echo $c(1), "\n";
echo "14: "; $c = ['M', 's']; echo $c(2), "\n";
echo "15: "; $c = [new M, 'i']; echo $c(3), "\n";
echo "16: "; $c = new M; echo $c(4), call_user_func($c, 5), "\n";
echo "17: "; echo call_user_func('M::s', 6), call_user_func(['M', 's'], 7), "\n";
echo "18: "; $f = strlen(...); echo $f("abcd"), "\n";
echo "19: "; $f = f(...); echo $f(), $f("z"), "\n";
echo "20: "; $f = g(...); echo $f(b: 1, a: 2), "\n";
echo "21: "; $f = M::s(...); echo $f(8), "\n";
echo "22: "; $f = (new M)->i(...); echo $f(9), "\n";
echo "23: "; $o = new M; $f = $o(...); echo $f(10), "\n";
echo "24: "; $n = 'strtoupper'; $f = $n(...); echo $f("q"), "\n";
echo "26: "; $f = 'g'; echo $f(...)("p", "q"), "\n";
echo "27: "; $f = fn($x) => $x; $g = $f(...); var_dump($f === $g); echo $g(27), "\n";
echo "28: "; $a = [1]; $f = rf(...); $r = &$f($a); $r = 9; echo $a[0], "\n";
echo "31: "; $f = function ($a, $b = 'B', ...$rest) { return $a . $b . count($rest); }; echo call_user_func_array($f, ['a' => 1]), "\n";
echo "34: "; $f = 'f'; echo "{$f('i')}", "\n";
echo "35: "; echo (strlen(...))("xy"), "\n";
echo "36: "; echo ('strlen')("xyz"), "\n";
echo "37: "; echo ['M', 's'](37), "\n";
echo "38: "; $f = fn() => fn() => fn() => 38; echo $f()()(), "\n";
