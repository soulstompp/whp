<?php
// Named arguments to functions, methods, constructors and built-ins, and variadics collecting by name
function inner(int $b = 0) { return $b * 10; }
function outer(int $a, int $b = 2) { return [$a, $b]; }
var_dump(outer(b: inner(b: 3), a: inner(...['b' => 1])));
class K {
    public function __construct(public int $x = 1, public string $y = "d", ...$rest) { var_dump($rest); }
    public static function s(string $p, int ...$q) { return [$p, $q]; }
    public function m(&$r, $v = 5) { $r = $v; }
}
var_dump(new K(y: "z"));
var_dump(new K(...[7, 'y' => 'w', 'extra' => 3]));
var_dump(K::s(p: "a"));
var_dump(K::s("a", 1, "2", ...[3]));
$o = new K; $z = 0; $o->m(v: 9, r: $z); var_dump($z);
$arr = [3, 1, 2]; sort(array: $arr, flags: SORT_STRING); var_dump($arr);
var_dump(count(value: [1, 2, 3]));
var_dump(implode(separator: ",", array: [1, 2]));
var_dump(round(num: 2.5, precision: 0));
var_dump(in_array(needle: "1", haystack: [1], strict: true));
var_dump(number_format(1234.5, thousands_separator: " ", decimals: 1));
var_dump(trim(characters: "x", string: "xaxx"));
var_dump(str_pad(string: "a", length: 4, pad_type: STR_PAD_BOTH));
var_dump(array_search(strict: false, needle: 2, haystack: [1, 2]));
var_dump(intval("12", base: 8));
var_dump(json_encode(flags: JSON_UNESCAPED_SLASHES, value: "/"));
var_dump(max(...[1, 9]), min(1, ...[0, 5]));
function nn($a = 1, $b = 2, $c = 3) { return func_num_args(); }
var_dump(nn(...[1, 2, 3]), nn(c: 1), nn());
function by(&...$xs) { foreach ($xs as &$x) { $x .= "!"; } }
$s1 = "a"; $s2 = "b"; by($s1, $s2); var_dump($s1, $s2);
function tvr(int &...$xs) { }
$q1 = "5"; $q2 = 6.0; tvr($q1, $q2); var_dump($q1, $q2);
var_dump(array_fill(count: 2, value: "v", start_index: 3));
var_dump(htmlspecialchars("<'>", flags: ENT_NOQUOTES));
var_dump(substr(offset: 1, string: "abc"));
var_dump(explode(separator: ",", string: "a,b,c", limit: -1));
var_dump(str_contains(haystack: "abc", needle: "b"));
var_dump(abs(num: -3));
var_dump(strlen(...["string" => "abcd"]));
function r(&$x) { $x = 5; }
function rr(&...$xs) { foreach ($xs as &$x) { $x++; } }
function v(...$xs) { return $xs; }
$v = 1; r(x: $v); var_dump($v);
$p = 1; $q = 2; rr($p, $q); var_dump($p, $q);
var_dump(v(1, 2, x: 3, y: 4));
var_dump(v(...['x' => 1], ...['y' => 2]));
class C { function __call($n, $a) { var_dump($n, $a); } static function __callStatic($n, $a) { var_dump($n, $a); } }
(new C)->m(1, k: 2);
C::s(k: 3);
class P { function __construct(public int $x = 1, public int $y = 2) {} }
var_dump(new P(y: 5));
class S { static function m(int $a, $b = 0) { return [$a, $b]; } function i($a = 0, $b = 0) { return [$a, $b]; } }
var_dump(S::m(b: 1, a: 2)); var_dump((new S)->i(b: 9));
var_dump(str_pad("a", 5, pad_type: STR_PAD_LEFT));
var_dump(json_encode(value: [1], flags: JSON_PRETTY_PRINT));
var_dump(array_slice([1, 2, 3], 1, preserve_keys: true));
var_dump(explode(",", "a,b", limit: 1));
var_dump(htmlspecialchars("<a>&amp;", double_encode: false));
var_dump(substr("abc", 1, length: null));
try { var_dump(max(value: 1)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { var_dump(max(1, 2, value: 1)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
var_dump(max(...[1, 5, 3]));
var_dump(sprintf(...["%s-%s", "a", "b"]));
var_dump(strlen(...["string" => "abc"]));
$arr = [3, 1, 2]; sort(array: $arr); var_dump($arr);
function kw(int $array, int $class) { return $array + $class; } var_dump(kw(array: 1, class: 2));
