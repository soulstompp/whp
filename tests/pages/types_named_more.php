<?php
// Named arguments with __toString, parent constructors, interfaces, references returned, and the built-ins whp runs on its own
class T { function __toString(): string { return "T!"; } }
function s(string $a = "x", string $b = "y") { return $a . $b; }
var_dump(s(b: new T));
var_dump(s(...['b' => new T, 'a' => new T]));
var_dump(strlen(string: new T));
var_dump(str_pad(new T, pad_type: STR_PAD_LEFT, length: 4));
class P { function __construct(public int $a, public int $b = 2) {} }
class C extends P { function __construct(int $z) { parent::__construct(b: $z, a: 1); } }
var_dump(new C(9));
$cls = "P"; var_dump(new $cls(b: 3, a: 4));
interface I { function m(int $x, int $y = 0); }
class Im implements I { function m(int $x, int $y = 0) { return $x - $y; } }
$o = new Im; var_dump($o->m(y: 1, x: 5));
function &refret(array &$arr) { return $arr[0]; }
$a = [1]; $r = &refret(arr: $a); $r = 7; var_dump($a);
function deep($a, $b) { return $a . $b; }
var_dump(deep(b: deep(b: "1", a: "2"), a: deep(...["a" => "3", "b" => "4"])));
function f(int $a, string ...$rest) { return [$a, $rest]; }
function t() { throw new Exception("t"); }
try { f(a: 1, b: t()); } catch (Exception $e) { echo "caught ", $e->getMessage(), "\n"; }
try { f(1, ...[t()]); } catch (Exception $e) { echo "caught ", $e->getMessage(), "\n"; }
var_dump(f(1, ...["k" => "v"], ...["j" => "w"]));
function g(int $x) { return $x; }
echo "next\n";
try { g(x: 1, y: t()); } catch (Exception $e) { echo "caught ", $e->getMessage(), "\n"; }
var_dump(g(x: 5));
var_dump(array_sum(array: [1, 2]), array_reverse(array: [1, 2], preserve_keys: true));
var_dump(json_encode(value: ["a" => 1], depth: 1));
var_dump(number_format(num: 1.5));
var_dump(in_array(1, haystack: [1]));
define(value: 5, constant_name: "FIVE"); var_dump(FIVE);
var_dump(constant(name: "FIVE"), defined(constant_name: "FIVE"));
function ff() {} var_dump(function_exists(function: "ff"));
class A {} $o = new A;
var_dump(get_class(object: $o), class_exists(class: "A"), is_a(class: "A", object_or_class: $o));
var_dump(is_a(allow_string: true, object_or_class: "A", class: "A"));
class It implements IteratorAggregate { function getIterator(): Iterator { return new ArrayIterator([1, 2]); } }
$arr = [3, 1]; var_dump(array_pop(array: $arr), $arr);
var_dump(intdiv(num2: 2, num1: 7));
var_dump(str_repeat(...["a", "times" => 3]));
var_dump(htmlspecialchars(string: "&amp;", double_encode: false, flags: ENT_QUOTES));
function v(int|string ...$xs) { return $xs; }
var_dump(v(...[1 => "a", 0 => "b"]));
var_dump(v(...[]), v(...[], ...[]));
function w($a, ...$r) { return func_num_args(); }
var_dump(w(...[1, 2, 3]), w(1), w(1, x: 2));
class Q { static function make(...$p) { return new static(...$p); } function __construct(public $a = 0, public $b = 0) {} }
var_dump(Q::make(b: 2));
function fv12(int $a = 1, int ...$r) { return [$a, $r]; }
echo "1: "; try { var_dump(fv12(r: "x")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(fv12(a: 2, q: "1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
function hv12(int $a, int $b = 2, int ...$r) { return [$a, $b, $r]; }
echo "3: "; try { var_dump(hv12(1, z: "no")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(hv12(1, 2, 3, "no")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
function fo13(array $opts = [], string ...$names) { return [$opts, $names]; }
var_dump(fo13(names: "x"));
abstract class Base { abstract function run(int $a, int $b = 0); }
class Impl extends Base { function run(int $a, int $b = 0) { return $a * 10 + $b; } }
$i = new Impl;
var_dump($i->run(b: 3, a: 4));
trait Tr { function t($x, $y = "y") { return $x . $y; } }
class UsesTr { use Tr; }
var_dump((new UsesTr)->t(y: "Y", x: "X"));
enum Suit: string { case H = "h"; case S = "s"; }
var_dump(Suit::from("h"));
function fs16(int ...$n) { return array_sum($n); }
$x = ["a" => 1, 2];
try { var_dump(fs16(...$x)); } catch (Error $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
var_dump(fs16(...[1, 2], ...["z" => 3]));
class M { function __call($n, $a) { return [$n, $a]; } }
$m = new M;
var_dump($m->go(...[1, "k" => 2]));
var_dump($m->go(1, ...["k" => 2], j: 3));
